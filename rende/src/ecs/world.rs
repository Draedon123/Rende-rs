use std::any::TypeId;

use rende_macros::impl_bundle;

use crate::{
  ecs::{
    Component, Entity,
    component_list::{ComponentList, TypeErasedComponentList},
    query::QueryData,
  },
  utils::SparseVec,
};

pub struct World {
  next_entity_id: usize,
  pub(crate) entities: SparseVec<Entity>,
  pub(crate) components: naga::FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
}

impl World {
  pub fn new() -> Self {
    Self {
      next_entity_id: 0,
      entities: SparseVec::new(),
      components: naga::FastHashMap::default(),
    }
  }

  pub fn spawn(&mut self) -> Entity {
    let entity_id = self.next_entity_id;
    let entity_index = entity_id;
    let entity = Entity::new(entity_id);

    self.entities.insert(entity_index, entity);

    self.next_entity_id += 1;
    entity
  }

  pub fn spawn_n(&mut self, n: usize) -> impl Iterator<Item = Entity> {
    (1..n).map(|_| self.spawn())
  }

  pub fn spawn_with<B: Bundle>(&mut self, components: B) -> Entity {
    let entity = self.spawn();

    components.insert(self, &entity);

    entity
  }

  pub fn spawn_batch<B: Bundle>(&mut self, bundles: impl Iterator<Item = B>) -> Vec<Entity> {
    bundles
      .into_iter()
      .map(|bundle| self.spawn_with(bundle))
      .collect()
  }

  pub fn despawn(&mut self, entity: Entity) {
    for component_list in self.components.values_mut() {
      component_list.remove(&entity);
    }

    let index: usize = entity.id().into();
    self.entities.remove(index);
  }

  pub fn insert<C: Component>(&mut self, entity: &Entity, component: C) {
    let type_id = TypeId::of::<C>();
    let components = self
      .components
      .entry(type_id)
      .or_insert_with(|| Box::new(ComponentList::<C>::new()));

    let components = components
      .as_any_mut()
      .downcast_mut::<ComponentList<C>>()
      .unwrap();

    components.add(entity, component);
  }

  pub fn get<C: Component>(&self, entity: &Entity) -> Option<&C> {
    let type_id = TypeId::of::<C>();
    let components = self.components.get(&type_id)?;
    let components = components
      .as_any()
      .downcast_ref::<ComponentList<C>>()
      .unwrap();

    components.get(entity)
  }

  pub fn get_mut<C: Component>(&mut self, entity: &Entity) -> Option<&mut C> {
    let type_id = TypeId::of::<C>();
    let components = self.components.get_mut(&type_id)?;
    let components = components
      .as_any_mut()
      .downcast_mut::<ComponentList<C>>()
      .unwrap();

    components.get_mut(entity)
  }

  pub fn query<'a, Query: QueryData + 'a>(
    &'a mut self,
  ) -> impl Iterator<Item = (Entity, Query::Item<'a>)> {
    let components = &mut self.components;

    Query::fetch(components, self.entities.as_slice())
  }

  pub fn query_single<'a, Query: QueryData + 'a>(
    &'a mut self,
  ) -> Option<(Entity, Query::Item<'a>)> {
    self.query::<Query>().next()
  }
}

impl Default for World {
  fn default() -> Self {
    Self::new()
  }
}

pub trait Bundle {
  fn insert(self, world: &mut World, entity: &Entity);
}

impl<C: Component> Bundle for C {
  fn insert(self, world: &mut World, entity: &Entity) {
    world.insert(entity, self);
  }
}

impl_bundle!(2);
impl_bundle!(3);
impl_bundle!(4);
impl_bundle!(5);
impl_bundle!(6);
impl_bundle!(7);
impl_bundle!(8);

#[cfg(test)]
mod tests {
  use rende_macros::Component;

  use super::*;

  #[derive(Clone, PartialEq, Debug, Copy, Component)]
  struct TestComponentA(u32);

  #[derive(Clone, PartialEq, Debug, Copy, Component)]
  struct TestComponentB(u32);

  #[derive(Clone, PartialEq, Debug, Copy, Component)]
  struct TestComponentC(u32);

  #[test]
  fn insert_and_get_component() {
    let mut world = World::new();

    let component_1 = TestComponentA(0);
    let component_2 = TestComponentA(1);

    let entity = world.spawn_with((component_1, component_2));

    assert_eq!(world.get::<TestComponentA>(&entity), Some(&component_2));
  }

  #[test]
  fn spawn_and_despawn_entity() {
    let mut world = World::new();
    let component = TestComponentA(0);
    let entity = world.spawn_with(component);

    world.despawn(entity);

    assert_eq!(world.get::<TestComponentA>(&entity), None);
  }

  #[test]
  fn entity_id_increments() {
    let mut world = World::new();

    world.spawn();
    world.spawn();
    world.spawn();

    let entity = world.spawn();
    let entity_id: usize = entity.id().into();

    assert_eq!(entity_id, 3);
  }

  #[test]
  fn query_single() {
    let mut world = World::new();

    let entity = world.spawn();
    let component_a = TestComponentA(0);
    let mut component_b = TestComponentB(1);

    world.insert(&entity, component_a);
    world.insert(&entity, component_b);

    assert_eq!(
      world.query_single::<&mut TestComponentB>(),
      Some((entity, &mut component_b))
    );
  }

  #[test]
  fn query_multiple() {
    let mut world = World::new();

    world.spawn();

    let mut a = TestComponentA(0);
    let b = TestComponentB(1);
    let c = TestComponentC(2);

    let entity_ab_1 = world.spawn_with((a, b));
    let entity_ab_2 = world.spawn_with((a, b));
    let entity_ac_1 = world.spawn_with((a, c));
    let entity_ac_2 = world.spawn_with((a, c));

    {
      let mut query_ab = world.query::<(&mut TestComponentA, &TestComponentB)>();

      assert_eq!(query_ab.next(), Some((entity_ab_1, (&mut a, &b))));
      assert_eq!(query_ab.next(), Some((entity_ab_2, (&mut a, &b))));
      assert_eq!(query_ab.next(), None);
    }

    {
      let mut query_ac = world.query::<(&mut TestComponentA, &TestComponentC)>();

      assert_eq!(query_ac.next(), Some((entity_ac_1, (&mut a, &c))));
      assert_eq!(query_ac.next(), Some((entity_ac_2, (&mut a, &c))));
      assert_eq!(query_ac.next(), None);
    }
  }

  #[test]
  fn query_empty() {
    let mut world = World::new();
    assert_eq!(world.query::<&TestComponentA>().next(), None);
    assert_eq!(world.query_single::<&TestComponentA>(), None);

    let entity = world.spawn();
    assert_eq!(world.query::<&TestComponentA>().next(), None);
    assert_eq!(world.query_single::<&TestComponentA>(), None);

    world.insert(&entity, TestComponentB(0));
    assert_eq!(world.query::<&TestComponentA>().next(), None);
    assert_eq!(
      world.query::<(&TestComponentA, &TestComponentB)>().next(),
      None
    );

    assert_eq!(world.query_single::<&TestComponentA>(), None);
    assert_eq!(
      world.query_single::<(&TestComponentA, &TestComponentB)>(),
      None
    );
  }

  #[test]
  fn query_invalid() {
    let mut world = World::new();

    let component = TestComponentA(0);
    world.spawn_with(component);

    assert_eq!(
      world.query_single::<(&TestComponentA, &TestComponentA)>(),
      None
    );
  }
}
