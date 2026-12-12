use std::any::TypeId;

use rende_macros::impl_query_data;
use wgpu::naga::FastHashMap;

use crate::ecs::{
  Component, Entity, World,
  component_list::{ComponentList, TypeErasedComponentList},
};

pub struct Query<Q: QueryData>(std::marker::PhantomData<Q>);

pub trait QueryData {
  type Item<'a>;
  type Lists<'a>;

  fn get_lists<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
  ) -> Option<Self::Lists<'a>>;

  fn fetch<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &'a [Entity],
  ) -> Vec<(Entity, Self::Item<'a>)>;
}

pub trait ComponentAccess {
  type Component: Component;
  type Ref<'a>: std::ops::Deref<Target = Self::Component>;

  // const MUTABLE: bool;

  fn fetch<'a>(world: &'a mut World, entity: &Entity) -> Option<Self::Ref<'a>>;
  fn coerce<'a>(component: &'a mut Self::Component) -> Self::Ref<'a>;
}

impl<C: Component> ComponentAccess for &C {
  type Component = C;
  type Ref<'a> = &'a C;

  // const MUTABLE: bool = false;

  fn fetch<'a>(world: &'a mut World, entity: &Entity) -> Option<Self::Ref<'a>> {
    world.get(entity)
  }

  fn coerce<'a>(component: &'a mut Self::Component) -> Self::Ref<'a> {
    component
  }
}

impl<C: Component> ComponentAccess for &mut C {
  type Component = C;
  type Ref<'a> = &'a mut C;

  // const MUTABLE: bool = true;

  fn fetch<'a>(world: &'a mut World, entity: &Entity) -> Option<Self::Ref<'a>> {
    world.get_mut(entity)
  }

  fn coerce<'a>(component: &'a mut Self::Component) -> Self::Ref<'a> {
    component
  }
}

// TODO: macro this
impl<C: ComponentAccess> QueryData for C {
  type Item<'a> = C::Ref<'a>;
  type Lists<'a> = &'a mut ComponentList<C::Component>;

  fn get_lists<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
  ) -> Option<Self::Lists<'a>> {
    components
      .get_mut(&TypeId::of::<C::Component>())?
      .as_any_mut()
      .downcast_mut::<ComponentList<C::Component>>()
  }

  fn fetch<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &'a [Entity],
  ) -> Vec<(Entity, Self::Item<'a>)> {
    let list = match Self::get_lists(components) {
      Some(list) => list,
      None => return Vec::new(),
    };

    let matches = list.get_mut_multiple(entities);

    matches
      .filter_map(|(entity, component)| Some((entity, C::coerce(component?))))
      .collect()
  }
}

impl_query_data!(2);
impl_query_data!(3);
impl_query_data!(4);
impl_query_data!(5);
impl_query_data!(6);
impl_query_data!(7);
impl_query_data!(8);
