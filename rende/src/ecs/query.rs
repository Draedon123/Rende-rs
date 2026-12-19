use std::any::TypeId;

use naga::FastHashMap;
use rende_macros::impl_query_data;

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
  ) -> impl Iterator<Item = (Entity, Self::Item<'a>)>;
}

pub trait ComponentAccess {
  type Component: Component;
  type Ref<'a>: std::ops::Deref<Target = Self::Component>;

  fn fetch<'a>(world: &'a mut World, entity: &Entity) -> Option<Self::Ref<'a>>;
  fn coerce<'a>(component: &'a mut Self::Component) -> Self::Ref<'a>;
}

impl<C: Component> ComponentAccess for &C {
  type Component = C;
  type Ref<'a> = &'a C;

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

  fn fetch<'a>(world: &'a mut World, entity: &Entity) -> Option<Self::Ref<'a>> {
    world.get_mut(entity)
  }

  fn coerce<'a>(component: &'a mut Self::Component) -> Self::Ref<'a> {
    component
  }
}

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
  ) -> impl Iterator<Item = (Entity, Self::Item<'a>)> {
    Self::get_lists(components).into_iter().flat_map(|list| {
      list
        .get_mut_multiple(entities)
        .map(|(entity, component)| (entity, C::coerce(component)))
    })
  }
}

// impl_query_data!(2);
impl_query_data!(3);
impl_query_data!(4);
impl_query_data!(5);
impl_query_data!(6);
impl_query_data!(7);
impl_query_data!(8);

impl<C1: ComponentAccess, C2: ComponentAccess> QueryData for (C1, C2) {
  type Item<'a> = (C1::Ref<'a>, C2::Ref<'a>);
  type Lists<'a> = (
    &'a mut ComponentList<C1::Component>,
    &'a mut ComponentList<C2::Component>,
  );
  fn get_lists<'a>(
    components: &'a mut naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
  ) -> Option<Self::Lists<'a>> {
    let c1_type = TypeId::of::<C1::Component>();
    let c2_type = TypeId::of::<C2::Component>();
    let mut types = naga::FastHashSet::<TypeId>::default();
    types.insert(c1_type);
    types.insert(c2_type);
    if types.len() != 2usize {
      return None;
    }
    let [c1_list, c2_list] = components.get_disjoint_mut([&c1_type, &c2_type]);
    let c1_list = c1_list?.as_any_mut().downcast_mut()?;
    let c2_list = c2_list?.as_any_mut().downcast_mut()?;
    Some((c1_list, c2_list))
  }
  fn fetch<'a>(
    components: &'a mut naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
    entities: &'a [Entity],
  ) -> impl Iterator<Item = (Entity, Self::Item<'a>)> {
    QueryIter::<'a, C1, C2>::new(Self::get_lists(components), entities)
  }
}

pub struct QueryIter<'a, C1: ComponentAccess, C2: ComponentAccess> {
  c1_list: *mut ComponentList<C1::Component>,
  c2_list: *mut ComponentList<C2::Component>,
  entities: std::slice::Iter<'a, Entity>,
  queried_entities: naga::FastHashSet<Entity>,
}

impl<'a, C1: ComponentAccess, C2: ComponentAccess> QueryIter<'a, C1, C2> {
  pub fn new(
    lists: Option<(
      &'a mut ComponentList<C1::Component>,
      &'a mut ComponentList<C2::Component>,
    )>,
    entities: &'a [Entity],
  ) -> Self {
    match lists {
      Some(lists) => Self {
        c1_list: lists.0,
        c2_list: lists.1,
        entities: entities.iter(),
        queried_entities: naga::FastHashSet::default(),
      },
      None => Self {
        c1_list: std::ptr::null_mut(),
        c2_list: std::ptr::null_mut(),
        entities: [].iter(),
        queried_entities: naga::FastHashSet::default(),
      },
    }
  }
}

impl<'a, C1: ComponentAccess, C2: ComponentAccess> Iterator for QueryIter<'a, C1, C2> {
  type Item = (Entity, (C1::Ref<'a>, C2::Ref<'a>));

  fn next(&mut self) -> Option<Self::Item> {
    loop {
      let entity = *self.entities.next()?;
      if self.queried_entities.contains(&entity) {
        log::warn!("Duplicate entities passed into QueryIter: {:?}", entity);

        continue;
      };

      // SAFETY:
      //
      // - A component must not be yielded twice. This happens when the same entity is passed in,
      // which is prevented above, or if two entities share the same component, which is currently
      // impossible since ComponentList::add takes ownership of the component being added.
      // - `self.cx_list` must be valid pointers. They are only `null_mut` if `self.entities` is an
      // empty iterator, in which case, this block is never reached
      // - `self.cx_list` should not be mutated while this exists. This will never happen since
      // QueryIter::new takes in an exclusive mutable reference to the lists

      unsafe {
        let Some(c1) = (*self.c1_list).get_mut(&entity) else {
          continue;
        };

        let Some(c2) = (*self.c2_list).get_mut(&entity) else {
          continue;
        };

        return Some((entity, (C1::coerce(c1), C2::coerce(c2))));
      }
    }
  }
}
