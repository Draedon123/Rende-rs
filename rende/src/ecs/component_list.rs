use std::any::Any;

use crate::{
  ecs::{Component, Entity},
  utils::SparseVec,
};

pub trait TypeErasedComponentList {
  fn remove(&mut self, entity: &Entity);

  fn as_any(&self) -> &dyn Any;
  fn as_any_mut(&mut self) -> &mut dyn Any;
}

#[derive(Default)]
pub struct ComponentList<C: Component> {
  components: SparseVec<C>,
}

impl<C: Component> TypeErasedComponentList for ComponentList<C> {
  fn remove(&mut self, entity: &Entity) {
    let index: usize = entity.id().into();

    self.components.remove(index);
  }

  fn as_any(&self) -> &dyn Any {
    self
  }

  fn as_any_mut(&mut self) -> &mut dyn Any {
    self
  }
}

impl<C: Component> ComponentList<C> {
  pub fn new() -> Self {
    Self {
      components: SparseVec::new(),
    }
  }

  pub fn add(&mut self, entity: &Entity, component: C) {
    let index: usize = entity.id().into();

    self.components.insert(index, component);
  }

  pub fn get(&self, entity: &Entity) -> Option<&C> {
    let index: usize = entity.id().into();

    self.components.get(index)
  }

  pub fn get_mut(&mut self, entity: &Entity) -> Option<&mut C> {
    let index: usize = entity.id().into();

    self.components.get_mut(index)
  }

  pub fn get_mut_multiple<'a>(&'a mut self, entities: &'a [Entity]) -> MultipleMutIter<'a, C> {
    MultipleMutIter::new(self, entities)
  }
}

pub struct MultipleMutIter<'a, C: Component> {
  entities: naga::FastHashSet<Entity>,
  components: std::iter::Zip<std::slice::IterMut<'a, C>, std::slice::IterMut<'a, usize>>,
}

impl<'a, C: Component> MultipleMutIter<'a, C> {
  pub fn new(component_list: &'a mut ComponentList<C>, entities: &'a [Entity]) -> Self {
    let mut entities_set = naga::FastHashSet::default();

    entities.iter().for_each(|entity| {
      entities_set.insert(*entity);
    });

    Self {
      entities: entities_set,
      components: component_list.components.with_indices_mut(),
    }
  }
}

impl<'a, C: Component> Iterator for MultipleMutIter<'a, C> {
  type Item = (Entity, &'a mut C);

  fn next(&mut self) -> Option<Self::Item> {
    loop {
      let (component, entity_index) = self.components.next()?;
      let entity_id = *entity_index;
      let entity = Entity::new(entity_id);

      if self.entities.contains(&entity) {
        return Some((entity, component));
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use rende_macros::Component;

  use crate::ecs::World;

  use super::*;

  #[derive(Clone, PartialEq, Debug, Copy, Component)]
  struct TestComponent(u32);

  #[test]
  fn get_mut_multiple() {
    let mut world = World::new();
    let mut component_list = ComponentList::<TestComponent>::new();

    let entity_a = world.spawn();
    let entity_b = world.spawn();
    let entity_c = world.spawn();
    let entity_d = world.spawn();
    let entity_e = world.spawn();

    let component_b1 = TestComponent(0);
    let mut component_b2 = TestComponent(1);
    let mut component_c = TestComponent(2);

    component_list.add(&entity_b, component_b1);
    component_list.add(&entity_b, component_b2);
    component_list.add(&entity_c, component_c);

    assert_eq!(component_list.components.len(), 2);

    let entities = [entity_a, entity_b, entity_c, entity_d, entity_e];
    let mut components = component_list.get_mut_multiple(&entities);

    assert_eq!(components.next(), Some((entity_b, &mut component_b2)));
    assert_eq!(components.next(), Some((entity_c, &mut component_c)));
    assert_eq!(components.next(), None);
  }
}
