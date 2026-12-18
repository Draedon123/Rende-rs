use std::num::NonZeroUsize;

#[derive(Default)]
pub struct SparseVec<T> {
  /// Contains the item and its corresponding index in `self.indices`
  vec: Vec<(usize, T)>,
  /// Represents (index + 1) of the corresponding item in `self.`
  indices: Vec<Option<NonZeroUsize>>,
}

impl<T> SparseVec<T> {
  pub fn new() -> Self {
    Self {
      vec: Vec::new(),
      indices: Vec::new(),
    }
  }

  pub fn with_capacity(capacity: usize) -> Self {
    Self {
      vec: Vec::with_capacity(capacity),
      indices: Vec::new(),
    }
  }

  pub fn insert(&mut self, index: usize, item: T) {
    if index >= self.indices.len() {
      self.indices.resize(index + 1, None);
    }

    self.vec.push((index, item));
    // will never be `None` since `self.vec` just got pushed to
    self.indices[index] = NonZeroUsize::new(self.vec.len());
  }

  pub fn remove(&mut self, index: usize) -> Option<T> {
    let removed_item_index = std::mem::take(self.indices.get_mut(index)?)?.get() - 1;
    let index_of_last = self.vec.last()?.0;

    // will never be `None` since `usize + 1` is always non-zero
    self.indices[index_of_last] = NonZeroUsize::new(removed_item_index + 1);
    Some(self.vec.swap_remove(removed_item_index).1)
  }

  pub fn get(&self, index: usize) -> Option<&T> {
    let vec_index = self.indices.get(index)?.as_ref()?.get() - 1;

    self.vec.get(vec_index).map(|item| &item.1)
  }

  pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
    let vec_index = self.indices.get(index)?.as_ref()?.get() - 1;

    self.vec.get_mut(vec_index).map(|item| &mut item.1)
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
    vec.insert(1000, 100);

    assert_eq!(vec.len(), 3);

    assert_eq!(vec.get(0), Some(&10));
    assert_eq!(vec.get(10), Some(&50));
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
