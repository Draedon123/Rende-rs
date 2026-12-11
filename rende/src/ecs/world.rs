use std::any::TypeId;

use wgpu::naga::FastHashMap;

use crate::ecs::{
  Component, Entity,
  component_list::{ComponentList, TypeErasedComponentList},
};

#[derive(Default)]
pub struct World {
  next_entity_id: usize,
  components: FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
}

impl World {
  pub fn new() -> Self {
    Self {
      next_entity_id: 0,
      components: FastHashMap::default(),
    }
  }

  pub fn spawn(&mut self) -> Entity {
    let entity = Entity::new(self.next_entity_id);

    self.next_entity_id += 1;

    entity
  }

  pub fn despawn(&mut self, entity: Entity) {
    for component_list in self.components.values_mut() {
      component_list.remove(&entity);
    }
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
}

#[cfg(test)]
mod tests {
  use super::*;

  #[derive(Clone, PartialEq, Debug)]
  struct TestComponent(u32);
  impl Component for TestComponent {}

  #[test]
  fn insert_and_get_component() {
    let mut world = World::new();
    let entity = world.spawn();
    let component = TestComponent(0);

    world.insert(&entity, component.clone());

    assert_eq!(Some(&component), world.get::<TestComponent>(&entity));
  }

  #[test]
  fn spawn_and_despawn_entity() {
    let mut world = World::new();
    let entity = world.spawn();
    let component = TestComponent(0);

    world.insert(&entity, component.clone());
    world.despawn(entity);

    assert_eq!(None, world.get::<TestComponent>(&entity));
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
}
