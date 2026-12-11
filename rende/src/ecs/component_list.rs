use std::any::Any;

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

  /// # Safety
  /// This function is safe as long as multiple references to the same component are not mutated
  /// simultaneously and self.components is not modified while mutable references are alive
  pub unsafe fn get_mut_unsafe<'a>(&mut self, entity: &Entity) -> Option<&'a mut C> {
    let index = entity.id;

    if index >= self.components.len() {
      return None;
    }

    let pointer = self.components.as_mut_ptr();

    // TODO: make this 100% safe
    // TODO: when ComponentList is optimised to not be a sparse array, the safety of this
    // function will be jeapordised, since the underlying components will probably be moved around
    unsafe { (*pointer.add(index)).as_mut() }
  }
}
