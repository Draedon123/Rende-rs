use std::any::TypeId;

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

  unsafe fn fetch<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &[Entity],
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

  unsafe fn fetch<'a>(
    components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &[Entity],
  ) -> Vec<(Entity, Self::Item<'a>)> {
    let list = match Self::get_lists(components) {
      Some(list) => list,
      None => return Vec::new(),
    };

    let mut matches: Vec<(Entity, Self::Item<'a>)> = Default::default();

    for entity in entities {
      unsafe {
        // Soundness: currently, components cannot be shared between entities, so this is sound,
        // assuming no duplicate entities are passed in. However, this still rqeuires that this
        // function is not called twice such that multiple mutable references of the same component
        // are alive and mutated at the same time, and that the ComponentList is not modified while
        // references are alive.
        let component = list.get_mut_unsafe(entity);

        if let Some(component) = component {
          matches.push((*entity, C::coerce(component)));
        }
      }
    }

    matches
  }
}

// impl<C1: ComponentAccess, C2: ComponentAccess> QueryData for (C1, C2) {
//   type Item<'a> = (C1::Ref<'a>, C2::Ref<'a>);
//   type Lists<'a> = (
//     &'a mut ComponentList<C1::Component>,
//     &'a mut ComponentList<C2::Component>,
//   );

//   fn get_lists<'a>(
//     components: &'a mut FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
//   ) -> Option<Self::Lists<'a>> {
//     let c1_type = TypeId::of::<C1::Component>();
//     let c2_type = TypeId::of::<C2::Component>();

//     if c1_type == c2_type {
//       return None;
//     }

//     let [c1_list, c2_list] = components.get_disjoint_mut([&c1_type, &c2_type]);

//     let c1_list: &'a mut ComponentList<C1::Component> = c1_list?.as_any_mut().downcast_mut()?;
//     let c2_list: &'a mut ComponentList<C2::Component> = c2_list?.as_any_mut().downcast_mut()?;

//     Some((c1_list, c2_list))
//   }
// }
