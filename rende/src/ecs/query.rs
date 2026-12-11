use crate::ecs::{Component, Entity, World};

pub struct Query<Q: QueryData>(std::marker::PhantomData<Q>);

pub trait QueryData {
  type Item<'a>;

  fn fetch<'a>(world: &'a World, entity: &Entity) -> Option<Self::Item<'a>>;
}

// TODO: macro this
impl<C: Component> QueryData for C {
  type Item<'a> = &'a C;

  fn fetch<'a>(world: &'a World, entity: &Entity) -> Option<Self::Item<'a>> {
    world.get::<C>(entity)
  }
}

impl<C1: Component, C2: Component> QueryData for (C1, C2) {
  type Item<'a> = (&'a C1, &'a C2);

  fn fetch<'a>(world: &'a World, entity: &Entity) -> Option<Self::Item<'a>> {
    let c1 = world.get::<C1>(entity);
    let c2 = world.get::<C2>(entity);

    match (c1, c2) {
      (Some(c1), Some(c2)) => Some((c1, c2)),
      _ => None,
    }
  }
}

impl<C1: Component, C2: Component, C3: Component> QueryData for (C1, C2, C3) {
  type Item<'a> = (&'a C1, &'a C2, &'a C3);

  fn fetch<'a>(world: &'a World, entity: &Entity) -> Option<Self::Item<'a>> {
    let c1 = world.get::<C1>(entity);
    let c2 = world.get::<C2>(entity);
    let c3 = world.get::<C3>(entity);

    match (c1, c2, c3) {
      (Some(c1), Some(c2), Some(c3)) => Some((c1, c2, c3)),
      _ => None,
    }
  }
}
