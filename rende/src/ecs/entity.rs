#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entity {
  pub id: usize,
}

impl Entity {
  pub fn new(id: usize) -> Self {
    Self { id }
  }
}
