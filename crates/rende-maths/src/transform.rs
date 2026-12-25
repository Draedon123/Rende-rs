use std::cell::Cell;

use glam::{Mat3, Mat4, Quat, Vec3};
use rende_ecs::Component;
use rende_macros::Component;

#[derive(Clone, Debug, Component)]
pub struct Transform {
  position: Vec3,
  rotation: Quat,
  scale: Vec3,

  model_matrix: Cell<Mat4>,
  normal_matrix: Cell<Mat3>,
  dirty: Cell<bool>,
}

impl Transform {
  /// Creates a new [`Transform`] from a position, rotation, and scale. `rotation` must be
  /// normalised and every component of `scale` must be positive
  pub fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
    debug_assert!(
      rotation.is_normalized(),
      "Transform::new: rotation must be normalised"
    );
    debug_assert!(
      scale.x > 0.0 && scale.y > 0.0 && scale.z > 0.0,
      "Transform::new: every component of scale must be positive"
    );

    Self {
      position,
      rotation,
      scale,
      model_matrix: Default::default(),
      normal_matrix: Default::default(),
      dirty: Cell::new(true),
    }
  }

  /// Creates a new [`Transform`] with position `position`
  pub fn from_position(position: Vec3) -> Self {
    Self::new(position, Quat::IDENTITY, Vec3::ONE)
  }

  /// Creates a new [`Transform`] with position `(x, y, z)`
  pub fn from_xyz(x: f32, y: f32, z: f32) -> Self {
    Self::from_position(Vec3::new(x, y, z))
  }

  /// Creates a new [`Transform`] with rotation `rotation`. `rotation` must be normalised
  pub fn from_rotation(rotation: Quat) -> Self {
    Self::new(Vec3::ZERO, rotation, Vec3::ONE)
  }

  /// Creates a new [`Transform`] with scale `scale`. Every component of `scale` must be positive
  pub fn from_scale(scale: Vec3) -> Self {
    Self::new(Vec3::ZERO, Quat::IDENTITY, scale)
  }

  /// Creates a new [`Transform`] with the same rotation and scale as `self`, but with position
  /// `position`
  pub fn with_position(&self, position: Vec3) -> Self {
    Self::new(position, self.rotation, self.scale)
  }

  /// Creates a new [`Transform`] with the same position and scale as `self`, but with rotation
  /// `rotation`
  pub fn with_rotation(&self, rotation: Quat) -> Self {
    Self::new(self.position, rotation, self.scale)
  }

  /// Creates a new [`Transform`] with the same position and rotation as `self`, but with scale
  /// `scale`
  pub fn with_scale(&self, scale: Vec3) -> Self {
    Self::new(self.position, self.rotation, scale)
  }

  /// Returns a copy of the model matrix
  pub fn model_matrix(&self) -> Mat4 {
    self.update_matrices_if_dirty();
    self.model_matrix.get()
  }

  /// Returns a copy of the normal matrix
  pub fn normal_matrix(&self) -> Mat3 {
    self.update_matrices_if_dirty();
    self.normal_matrix.get()
  }

  fn calculate_model_matrix(&self) -> Mat4 {
    Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
  }

  fn calculate_normal_matrix(&self) -> Mat3 {
    Mat3::from_mat4(self.model_matrix()).inverse().transpose()
  }

  fn update_matrices_if_dirty(&self) {
    if !self.dirty.get() {
      return;
    }

    self.dirty.set(false);

    let model_matrix = self.calculate_model_matrix();
    self.model_matrix.set(model_matrix);

    let normal_matrix = self.calculate_normal_matrix();
    self.normal_matrix.set(normal_matrix);
  }

  /// Returns a copy of the position
  pub fn position(&self) -> Vec3 {
    self.position
  }

  /// Returns a copy of the rotation
  pub fn rotation(&self) -> Quat {
    self.rotation
  }

  /// Returns a copy of the scale
  pub fn scale(&self) -> Vec3 {
    self.scale
  }

  /// Returns a mutable reference to the position
  pub fn position_mut(&mut self) -> &mut Vec3 {
    self.dirty.set(true);
    &mut self.position
  }

  /// Returns a mutable reference to the rotation
  pub fn rotation_mut(&mut self) -> &mut Quat {
    self.dirty.set(true);
    &mut self.rotation
  }

  /// Returns a mutable reference to the scale
  pub fn scale_mut(&mut self) -> &mut Vec3 {
    self.dirty.set(true);
    &mut self.scale
  }

  /// Sets the position
  pub fn set_position(&mut self, position: Vec3) {
    self.position = position;
    self.dirty.set(true);
  }

  /// Sets the rotation. `rotation` must be normalised
  pub fn set_rotation(&mut self, rotation: Quat) {
    debug_assert!(
      rotation.is_normalized(),
      "Transform::set_rotation: rotation must be normalised"
    );

    self.rotation = rotation;
    self.dirty.set(true);
  }

  /// Sets the scale. Every component of `scale` must be positive
  pub fn set_scale(&mut self, scale: Vec3) {
    debug_assert!(
      scale.x > 0.0 && scale.y > 0.0 && scale.z > 0.0,
      "Transform::set_scale: every component of scale must be positive"
    );

    self.scale = scale;
    self.dirty.set(true);
  }

  /// Translates by `translation`
  pub fn translate(&mut self, translation: Vec3) {
    self.position += translation;
    self.dirty.set(true);
  }

  /// Rotates by `rotation`. `rotation` must be normalised
  pub fn rotate(&mut self, rotation: Quat) {
    debug_assert!(
      rotation.is_normalized(),
      "Transform::rotate: rotation must be normalised"
    );

    self.rotation *= rotation;
    self.dirty.set(true);
  }

  /// Scales by `scale`. Every component of `scale` must be positive
  pub fn scale_by(&mut self, scale: Vec3) {
    debug_assert!(
      scale.x > 0.0 && scale.y > 0.0 && scale.z > 0.0,
      "Transform::scale_by: every component of scale must be positive"
    );

    self.scale *= scale;
    self.dirty.set(true);
  }

  /// The x component of the position
  pub fn x(&self) -> f32 {
    self.position.x
  }

  /// The y component of the position
  pub fn y(&self) -> f32 {
    self.position.y
  }

  /// The z component of the position
  pub fn z(&self) -> f32 {
    self.position.z
  }

  /// Sets the x component of the position
  pub fn set_x(&mut self, x: f32) {
    self.position.x = x;
    self.dirty.set(true);
  }

  /// Sets the y component of the position
  pub fn set_y(&mut self, y: f32) {
    self.position.y = y;
    self.dirty.set(true);
  }

  /// Sets the z component of the position
  pub fn set_z(&mut self, z: f32) {
    self.position.z = z;
    self.dirty.set(true);
  }

  /// The x component of the scale
  pub fn scale_x(&self) -> f32 {
    self.scale.x
  }

  /// The y component of the scale
  pub fn scale_y(&self) -> f32 {
    self.scale.y
  }

  /// The z component of the scale
  pub fn scale_z(&self) -> f32 {
    self.scale.z
  }

  /// Sets the x component of the scale. `x` must be positive
  pub fn set_scale_x(&mut self, x: f32) {
    debug_assert!(x > 0.0, "Transform::set_scale_x: x must be positive");

    self.scale.x = x;
    self.dirty.set(true);
  }

  /// Sets the y component of the scale. `y` must be positive
  pub fn set_scale_y(&mut self, y: f32) {
    debug_assert!(y > 0.0, "Transform::set_scale_y: y must be positive");

    self.scale.y = y;
    self.dirty.set(true);
  }

  /// Sets the z component of the scale. `z` must be positive
  pub fn set_scale_z(&mut self, z: f32) {
    debug_assert!(z > 0.0, "Transform::set_scale_z: z must be positive");

    self.scale.z = z;
    self.dirty.set(true);
  }

  /// The forward vector. This assumes the default (i.e., rotationless) forward direction is the
  /// +Z direction
  pub fn forward(&self) -> Vec3 {
    debug_assert!(
      self.rotation.is_normalized(),
      "Transform::forward: the transform's rotation is not normalised"
    );

    self.rotation.mul_vec3(Vec3::Z)
  }

  /// Rotates the transform to face `target`. Assumes the UP direction is the +Y direction
  pub fn look_at(&mut self, target: Vec3) {
    self.rotation = glam::camera::lh::view::look_at_quat(self.position, target, Vec3::Y).inverse();
    self.dirty.set(true)
  }
}

impl Default for Transform {
  fn default() -> Self {
    let position = Vec3::ZERO;
    let rotation = Quat::IDENTITY;
    let scale = Vec3::ONE;

    Self::new(position, rotation, scale)
  }
}
