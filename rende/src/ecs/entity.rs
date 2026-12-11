#[derive(Clone, Copy, Debug, PartialEq)]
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
