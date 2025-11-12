use core::f64;

use crate::color::Color3;
use crate::direction::Direction;
use crate::point::{Point, Point3};
use crate::vec3::Vec3;

pub struct Ray<P: Point, D: Direction> {
    origin: P,
    direction: D,
}

impl<P: Point, D: Direction> Ray<P, D> {
    pub fn new(origin: P, direction: D) -> Ray<P, D> {
        Ray { origin, direction }
    }
    pub fn origin(&self) -> &Vec3 {
        &self.origin
    }
    pub fn direction(&self) -> &Vec3 {
        &self.direction
    }
    pub fn at(&self, t: f64) -> Vec3 {
        self.origin() + &(self.direction() * t)
    }

    pub fn ray_color(&self) -> Color3 {
        let center = Point3::new(0.0, 0.0, -0.7);

        if let Some(t) = self.hit_sphere(&center, 0.5) {
            let n = Point3(Vec3::unit_vector(&(self.at(t) - *center)));
            return Color3::new_from_vec3(0.5 * (*n + 1.0));
        }
        let unit_direction = Vec3::unit_vector(self.direction());
        let a = 0.5 * (unit_direction.1 + 1.0);
        let vec3 = (1.0 - a) * Vec3::from(1.0, 1.0, 1.0) + a * Vec3::from(0.5, 0.7, 1.0);
        Color3::new_from_vec3(vec3)
    }

    fn hit_sphere(&self, center: &Vec3, radius: f64) -> Option<f64> {
        let oc = center - self.origin();
        let a = self.direction().len_square();
        let h = Vec3::dot(self.direction(), &oc);
        let c = oc.len_square() - radius.powi(2);
        let discriminant = h.powi(2) - a * c;
        if discriminant < 0.0 {
            None
        } else {
            Some((h - discriminant.sqrt()) / a)
        }
    }
}
