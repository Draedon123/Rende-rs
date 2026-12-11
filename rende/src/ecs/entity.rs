#[derive(Clone, Copy, Debug, PartialEq, Hash, Eq)]
pub struct Entity {
  // TODO: generations?
  pub id: usize,
  pub index: usize,
}

impl Entity {
  pub fn new(id: usize, index: usize) -> Self {
    Self { id, index }
  }
}
