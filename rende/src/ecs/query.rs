use std::any::TypeId;

use wgpu::naga::{FastHashMap, FastHashSet};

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

  const MUTABLE: bool;

  fn fetch<'a>(world: &'a mut World, entity: &Entity) -> Option<Self::Ref<'a>>;
  fn coerce<'a>(component: &'a mut Self::Component) -> Self::Ref<'a>;
}

impl<C: Component> ComponentAccess for &C {
  type Component = C;
  type Ref<'a> = &'a C;

  const MUTABLE: bool = false;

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

  const MUTABLE: bool = true;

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

impl<C1: ComponentAccess, C2: ComponentAccess> QueryData for (C1, C2) {
  type Item<'a> = (C1::Ref<'a>, C2::Ref<'a>);
  type Lists<'a> = (
    &'a mut ComponentList<C1::Component>,
    &'a mut ComponentList<C2::Component>,
  );

  fn get_lists<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
  ) -> Option<Self::Lists<'a>> {
    let c1_type = TypeId::of::<C1::Component>();
    let c2_type = TypeId::of::<C2::Component>();

    if c1_type == c2_type {
      return None;
    }

    let [c1_list, c2_list] = components.get_disjoint_mut([&c1_type, &c2_type]);

    let c1_list: &'a mut ComponentList<C1::Component> = c1_list?.as_any_mut().downcast_mut()?;
    let c2_list: &'a mut ComponentList<C2::Component> = c2_list?.as_any_mut().downcast_mut()?;

    Some((c1_list, c2_list))
  }

  fn fetch<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &'a [Entity],
  ) -> Vec<(Entity, Self::Item<'a>)> {
    let (c1_list, c2_list) = match Self::get_lists(components) {
      Some(list) => list,
      None => return Vec::new(),
    };

    let c1_matches = c1_list.get_mut_multiple(entities);
    let c2_matches = c2_list.get_mut_multiple(entities);

    c1_matches
      .zip(c2_matches)
      .filter_map(|((e1, c1), (e2, c2))| {
        debug_assert_eq!(e1, e2);

        Some((e1, (C1::coerce(c1?), C2::coerce(c2?))))
      })
      .collect()
  }
}

impl<C1: ComponentAccess, C2: ComponentAccess, C3: ComponentAccess> QueryData for (C1, C2, C3) {
  type Item<'a> = (C1::Ref<'a>, C2::Ref<'a>, C3::Ref<'a>);
  type Lists<'a> = (
    &'a mut ComponentList<C1::Component>,
    &'a mut ComponentList<C2::Component>,
    &'a mut ComponentList<C3::Component>,
  );

  fn get_lists<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
  ) -> Option<Self::Lists<'a>> {
    let c1_type = TypeId::of::<C1::Component>();
    let c2_type = TypeId::of::<C2::Component>();
    let c3_type = TypeId::of::<C3::Component>();

    let mut types = FastHashSet::<TypeId>::default();

    types.insert(c1_type);
    types.insert(c2_type);
    types.insert(c3_type);

    if types.len() != 3 {
      return None;
    }

    let [c1_list, c2_list, c3_list] = components.get_disjoint_mut([&c1_type, &c2_type, &c3_type]);

    let c1_list: &'a mut ComponentList<C1::Component> = c1_list?.as_any_mut().downcast_mut()?;
    let c2_list: &'a mut ComponentList<C2::Component> = c2_list?.as_any_mut().downcast_mut()?;
    let c3_list: &'a mut ComponentList<C3::Component> = c3_list?.as_any_mut().downcast_mut()?;

    Some((c1_list, c2_list, c3_list))
  }

  fn fetch<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &'a [Entity],
  ) -> Vec<(Entity, Self::Item<'a>)> {
    let (c1_list, c2_list, c3_list) = match Self::get_lists(components) {
      Some(list) => list,
      None => return Vec::new(),
    };

    let c1_matches = c1_list.get_mut_multiple(entities);
    let c2_matches = c2_list.get_mut_multiple(entities);
    let c3_matches = c3_list.get_mut_multiple(entities);

    c1_matches
      .zip(c2_matches)
      .zip(c3_matches)
      .filter_map(|(((entity, c1), (_, c2)), (_, c3))| {
        Some((entity, (C1::coerce(c1?), C2::coerce(c2?), C3::coerce(c3?))))
      })
      .collect()
  }
}
