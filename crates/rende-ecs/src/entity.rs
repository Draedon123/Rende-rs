#[derive(Clone, Copy, Debug, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct Entity {
  id: EntityId,
}

#[derive(Clone, Copy, Debug, PartialEq, Hash, Eq, PartialOrd, Ord)]
pub struct EntityId(usize);

impl Entity {
  pub fn new(id: usize) -> Self {
    Self { id: EntityId(id) }
  }

  pub fn id(&self) -> EntityId {
    self.id
  }
}

impl From<EntityId> for usize {
  fn from(value: EntityId) -> Self {
    value.0
  }
}
