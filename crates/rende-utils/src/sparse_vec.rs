use std::{
  iter::Zip,
  num::NonZeroUsize,
  slice::{Iter, IterMut},
};

#[derive(Default)]
pub struct SparseVec<T> {
  vec: Vec<T>,
  /// Contains the item's corresponding index in `self.indices`.
  reverse_index_map: Vec<usize>,
  /// Represents (index + 1) of the corresponding item in `self.`
  indices: Vec<Option<NonZeroUsize>>,
}

impl<T> SparseVec<T> {
  pub fn new() -> Self {
    Self {
      vec: Vec::new(),
      reverse_index_map: Vec::new(),
      indices: Vec::new(),
    }
  }

  pub fn with_capacity(capacity: usize) -> Self {
    Self {
      vec: Vec::with_capacity(capacity),
      reverse_index_map: Vec::with_capacity(capacity),
      indices: Vec::new(),
    }
  }

  pub fn insert(&mut self, index: usize, item: T) {
    if index >= self.indices.len() {
      self.indices.resize(index + 1, None);
    }

    let existing_index = self.indices[index];
    if let Some(existing_index) = existing_index {
      self.vec[existing_index.get() - 1] = item;

      return;
    };

    self.vec.push(item);
    self.reverse_index_map.push(index);
    // will never be `None` since `self.vec` just got pushed to
    self.indices[index] = NonZeroUsize::new(self.vec.len());
  }

  pub fn remove(&mut self, index: usize) -> Option<T> {
    let removed_item_index = core::mem::take(self.indices.get_mut(index)?)?.get() - 1;
    let index_of_last = *self.reverse_index_map.last()?;

    // will never be `None` since `usize + 1` is always non-zero
    self.indices[index_of_last] = NonZeroUsize::new(removed_item_index + 1);

    self.reverse_index_map.swap_remove(removed_item_index);
    Some(self.vec.swap_remove(removed_item_index))
  }

  pub fn get(&self, index: usize) -> Option<&T> {
    let vec_index = self.indices.get(index)?.as_ref()?.get() - 1;

    self.vec.get(vec_index)
  }

  pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
    let vec_index = self.indices.get(index)?.as_ref()?.get() - 1;

    self.vec.get_mut(vec_index)
  }

  pub fn iter(&self) -> Iter<'_, T> {
    self.vec.iter()
  }

  pub fn iter_mut(&mut self) -> IterMut<'_, T> {
    self.vec.iter_mut()
  }

  pub fn with_indices(&self) -> Zip<Iter<'_, T>, Iter<'_, usize>> {
    self.vec.iter().zip(self.reverse_index_map.iter())
  }

  pub fn with_indices_mut(&mut self) -> Zip<IterMut<'_, T>, IterMut<'_, usize>> {
    self.vec.iter_mut().zip(self.reverse_index_map.iter_mut())
  }

  pub fn as_slice(&self) -> &[T] {
    self.vec.as_slice()
  }

  pub fn as_mut_slice(&mut self) -> &mut [T] {
    self.vec.as_mut_slice()
  }

  pub fn len(&self) -> usize {
    self.vec.len()
  }

  pub fn is_empty(&self) -> bool {
    self.vec.is_empty()
  }

  pub fn capacity(&self) -> usize {
    self.vec.capacity()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn set_and_get() {
    let mut vec = SparseVec::<i32>::new();

    vec.insert(0, 10);
    vec.insert(10, 50);
    vec.insert(10, 60);
    vec.insert(1000, 100);

    assert_eq!(vec.len(), 3);

    assert_eq!(vec.get(0), Some(&10));
    assert_eq!(vec.get(10), Some(&60));
    assert_eq!(vec.get(1000), Some(&100));
    assert_eq!(vec.get(10000), None);
  }

  #[test]
  fn remove() {
    let mut vec = SparseVec::<i32>::new();

    vec.insert(0, 10);
    vec.insert(10, 50);
    vec.insert(1000, 100);

    assert_eq!(vec.len(), 3);
    assert_eq!(vec.remove(10), Some(50));

    assert_eq!(vec.len(), 2);
    assert_eq!(vec.get(10), None);

    vec.insert(10, 60);

    assert_eq!(vec.get(10), Some(&60));
    assert_eq!(vec.len(), 3);
  }

  #[test]
  fn len_and_capacity() {
    let mut vec = SparseVec::<i32>::with_capacity(32);

    assert!(vec.is_empty());
    assert_eq!(vec.len(), 0);
    assert_eq!(vec.capacity(), 32);

    vec.insert(0, 10);
    vec.insert(10, 50);
    vec.insert(1000, 100);

    assert!(!vec.is_empty());
    assert_eq!(vec.len(), 3);
    assert_eq!(vec.capacity(), 32);
  }
}
