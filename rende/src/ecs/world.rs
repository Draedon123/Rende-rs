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
  entities: Vec<Option<Entity>>,
  free_entity_indices: Vec<usize>,
  components: FastHashMap<TypeId, Box<dyn TypeErasedComponentList>>,
}

impl World {
  pub fn new() -> Self {
    Self {
      next_entity_id: 0,
      entities: Vec::new(),
      free_entity_indices: Vec::new(),
      components: FastHashMap::default(),
    }
  }

  pub fn spawn(&mut self) -> Entity {
    let entity_id = self.next_entity_id;
    let entity_index = self
      .free_entity_indices
      .pop()
      .unwrap_or(self.entities.len());
    let entity = Entity::new(entity_id, entity_index);

    if entity.index >= self.entities.len() {
      debug_assert_eq!(entity.index, self.entities.len());
      self.entities.push(Some(entity));
    } else {
      debug_assert_eq!(self.entities[entity.index], None);
      self.entities[entity.index] = Some(entity);
    }

    self.next_entity_id += 1;
    entity
  }

  pub fn despawn(&mut self, entity: Entity) {
    for component_list in self.components.values_mut() {
      component_list.remove(&entity);
      self.entities.swap_remove(entity.id);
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

  pub fn query<'a, Query: QueryData + 'a>(
    &'a self,
  ) -> impl Iterator<Item = (Entity, Query::Item<'a>)> {
    self.entities.iter().filter_map(|entity| {
      entity
        .map(|entity| Query::fetch(self, &entity).map(|components| (entity, components)))
        .flatten()
    })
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
    let component_b = TestComponentB(1);

    world.insert(&entity, component_a);
    world.insert(&entity, component_b);

    assert_eq!(
      world
        .query::<TestComponentB>()
        .next()
        .map(|result| result.1),
      Some(&component_b)
    );
  }
}
