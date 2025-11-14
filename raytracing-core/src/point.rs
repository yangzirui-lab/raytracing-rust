use crate::vec3::Vec3;
use std::ops::{Deref, DerefMut};

#[derive(Clone, Copy)]
pub struct Point3(pub Vec3);

impl Point3 {
    pub fn new(x: f64, y: f64, z: f64) -> Point3 {
        Point3(Vec3::from(x, y, z))
    }
}

impl Deref for Point3 {
    type Target = Vec3;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Point3 {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub trait Point: Deref<Target = Vec3> {
    fn x(&self) -> f64;
    fn y(&self) -> f64;
    fn z(&self) -> f64;
}

impl Point for Point3 {
    fn x(&self) -> f64 {
        self.0.0
    }

    fn y(&self) -> f64 {
        self.0.1
    }

    fn z(&self) -> f64 {
        self.0.2
    }
}
