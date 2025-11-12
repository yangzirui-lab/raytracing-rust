use std::ops::{Deref, DerefMut};

use crate::vec3::Vec3;

#[derive(Debug)]
pub struct Direction3(pub Vec3);

impl Direction3 {
    pub fn new(x: f64, y: f64, z: f64) -> Direction3 {
        Direction3(Vec3::from(x, y, z))
    }

    pub fn from(vec3: Vec3) -> Direction3 {
        Direction3(vec3)
    }
}

impl Deref for Direction3 {
    type Target = Vec3;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Direction3 {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
pub trait Direction: Deref<Target = Vec3> {}

impl Direction for Direction3 {}
