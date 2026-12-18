#[derive(Clone, Copy, Debug, PartialEq, Hash, Eq)]
pub struct Entity {
  // TODO: generations?
  pub id: usize,
}

impl Entity {
  pub fn new(id: usize) -> Self {
    Self { id }
  }
}
