use std::any::TypeId;

use wgpu::naga::FastHashMap;

use crate::ecs::{
  Component, Entity,
  component_list::{ComponentList, TypeErasedComponentList},
  query::QueryData,
};

#[derive(Default)]
pub struct World {
  next_entity_id: usize,
  pub(crate) entities: Vec<Entity>,
  pub(crate) components: FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
}

impl World {
  pub fn new() -> Self {
    Self {
      next_entity_id: 0,
      entities: Vec::new(),
      components: FastHashMap::default(),
    }
  }

  pub fn spawn(&mut self) -> Entity {
    let entity_id = self.next_entity_id;
    let entity = Entity::new(entity_id, self.next_entity_id);

    self.entities.push(entity);

    self.next_entity_id += 1;
    entity
  }

  pub fn spawn_n(&mut self, n: usize) -> Vec<Entity> {
    (1..n).map(|_| self.spawn()).collect()
  }

  pub fn spawn_with<C: Component>(&mut self, component: C) -> Entity {
    let entity = self.spawn();
    self.insert(&entity, component);

    entity
  }

  pub fn despawn(&mut self, entity: Entity) {
    for component_list in self.components.values_mut() {
      component_list.remove(&entity);
    }

    if let Some(e) = self.entities.last_mut() {
      e.index = entity.index;
    }

    self.entities.swap_remove(entity.index);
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

  pub fn query<'a, Query: QueryData + 'a>(&'a mut self) -> Vec<(Entity, Query::Item<'a>)> {
    let components = &mut self.components;

    Query::fetch(components, &self.entities)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[derive(Clone, PartialEq, Debug, Copy)]
  struct TestComponentA(u32);
  impl Component for TestComponentA {}

  #[derive(Clone, PartialEq, Debug, Copy)]
  struct TestComponentB(u32);
  impl Component for TestComponentB {}

  #[derive(Clone, PartialEq, Debug, Copy)]
  struct TestComponentC(u32);
  impl Component for TestComponentC {}

  #[test]
  fn insert_and_get_component() {
    let mut world = World::new();
    let entity = world.spawn();
    let component = TestComponentA(0);

    world.insert(&entity, component);

    assert_eq!(Some(&component), world.get::<TestComponentA>(&entity));
  }

  #[test]
  fn spawn_and_despawn_entity() {
    let mut world = World::new();
    let entity = world.spawn();
    let component = TestComponentA(0);

    world.insert(&entity, component);
    world.despawn(entity);

    assert_eq!(None, world.get::<TestComponentA>(&entity));
  }

  #[test]
  fn entity_id_increments() {
    let mut world = World::new();

    world.spawn();
    world.spawn();
    world.spawn();

    let entity = world.spawn();

    assert_eq!(entity.id, 3);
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
      world.query::<&mut TestComponentB>().first(),
      Some(&(entity, &mut component_b))
    );
  }

  #[test]
  fn query_multiple() {
    let mut world = World::new();

    world.spawn();
    let entity = world.spawn();
    world.spawn();

    let component_a = TestComponentA(0);
    let mut component_b = TestComponentB(1);
    let component_c = TestComponentC(2);

    world.insert(&entity, component_a);
    world.insert(&entity, component_b);
    world.insert(&entity, component_c);

    let query = world.query::<(&TestComponentA, &mut TestComponentB, &TestComponentC)>();
    let first_match = query.first();

    assert_eq!(
      first_match,
      Some(&(entity, (&component_a, &mut component_b, &component_c)))
    );
  }
}
