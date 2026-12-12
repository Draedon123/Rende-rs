use std::any::Any;

use wgpu::naga::FastHashSet;

use crate::ecs::{Component, Entity};

pub trait TypeErasedComponentList {
  fn remove(&mut self, entity: &Entity);

  fn as_any(&self) -> &dyn Any;
  fn as_any_mut(&mut self) -> &mut dyn Any;
}

#[derive(Default)]
pub struct ComponentList<C: Component> {
  // TODO: compact
  components: Vec<Option<C>>,
}

impl<C: Component> TypeErasedComponentList for ComponentList<C> {
  fn remove(&mut self, entity: &Entity) {
    // TODO: validation
    let index = entity.id;

    self.components[index] = None;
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
      components: Vec::new(),
    }
  }

  pub fn add(&mut self, entity: &Entity, component: C) {
    let index = entity.id;

    if self.components.len() <= index {
      self.components.resize_with(index + 1, || None);
    };

    self.components[index] = Some(component);
  }

  pub fn get(&self, entity: &Entity) -> Option<&C> {
    let index = entity.id;

    match self.components.get(index) {
      Some(Some(component)) => Some(component),
      _ => None,
    }
  }

  pub fn get_mut(&mut self, entity: &Entity) -> Option<&mut C> {
    let index = entity.id;

    match self.components.get_mut(index) {
      Some(Some(component)) => Some(component),
      _ => None,
    }
  }

  pub fn get_mut_multiple<'a>(&'a mut self, entities: &'a [Entity]) -> MultipleMutIter<'a, C> {
    MultipleMutIter::new(self, entities)
  }
}

pub struct MultipleMutIter<'a, C: Component> {
  entities: std::slice::Iter<'a, Entity>,
  slices: Vec<(usize, &'a mut [Option<C>])>,
  searched_indices: FastHashSet<usize>,
  num_components: usize,
}

impl<'a, C: Component> MultipleMutIter<'a, C> {
  pub fn new(component_list: &'a mut ComponentList<C>, entities: &'a [Entity]) -> Self {
    let mut slices: Vec<(usize, &mut [Option<C>])> = Vec::new();
    let entities = entities.iter();
    let num_components = component_list.components.len();

    slices.push((0, &mut component_list.components[..]));

    Self {
      slices,
      entities,
      searched_indices: FastHashSet::default(),
      num_components,
    }
  }
}

impl<'a, C: Component> Iterator for MultipleMutIter<'a, C> {
  type Item = (Entity, Option<&'a mut C>);

  fn next(&mut self) -> Option<Self::Item> {
    let entity = self.entities.next()?;
    let index = entity.id;

    if self.searched_indices.contains(&index) {
      return None;
    }

    self.searched_indices.insert(index);

    if index >= self.num_components {
      return Some((*entity, None));
    }

    let slice_index = self
      .slices
      .binary_search_by(|(slice_index, _)| slice_index.cmp(&index));
    let slice_index = match slice_index {
      Ok(index) => index,
      Err(index) => {
        if index > 0 {
          index - 1
        } else {
          0
        }
      }
    };

    let (slice_start_index, slice) = core::mem::take(self.slices.get_mut(slice_index).unwrap());
    let relative_index = index - slice_start_index;

    let (left, right) = slice.split_at_mut_checked(relative_index).unwrap();
    let right_split = right.split_first_mut();

    if right_split.is_none() {
      return Some((*entity, None));
    }

    let (component, right) = right_split.unwrap();

    self.slices[slice_index] = (slice_start_index, left);
    self.slices.insert(slice_index + 1, (index + 1, right));

    let component: Option<&mut C> = component.into();

    Some((*entity, component))
  }
}

#[cfg(test)]
mod tests {
  use crate::ecs::World;

  use super::*;

  #[derive(Clone, PartialEq, Debug, Copy)]
  struct TestComponent(u32);
  impl Component for TestComponent {}

  #[test]
  fn get_mut_multiple() {
    let mut world = World::new();
    let mut component_list = ComponentList::<TestComponent>::new();

    let entity_a = world.spawn();
    let entity_b = world.spawn();
    let entity_c = world.spawn();
    let entity_d = world.spawn();
    let entity_e = world.spawn();

    let mut component_b = TestComponent(0);
    let mut component_c = TestComponent(1);

    component_list.add(&entity_b, component_b);
    component_list.add(&entity_c, component_c);

    let entities = [entity_a, entity_b, entity_c, entity_d, entity_e];
    let mut components = component_list.get_mut_multiple(&entities);

    assert_eq!(components.next(), Some((entity_a, None)));
    assert_eq!(components.next(), Some((entity_b, Some(&mut component_b))));
    assert_eq!(components.next(), Some((entity_c, Some(&mut component_c))));
    assert_eq!(components.next(), Some((entity_d, None)));
    assert_eq!(components.next(), Some((entity_e, None)));
    assert_eq!(components.next(), None);
  }
}
