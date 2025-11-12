use std::{f64, sync::Arc};

use crate::{
    direction::Direction3, interval::Interval, material::Material, point::Point3, ray::Ray,
    vec3::Vec3,
};

#[derive(Clone)]
pub struct HitRecord {
    pub p: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub font_face: bool,
    pub mat: Option<Arc<dyn Material>>,
}

impl Default for HitRecord {
    fn default() -> Self {
        Self {
            p: Point3(Vec3::new()),
            normal: Vec3::new(),
            t: f64::MIN,
            font_face: true,
            mat: None,
        }
    }
}

impl HitRecord {
    pub fn with_face_normal(mut self, ray: &Ray<Point3, Direction3>, outward_normal: Vec3) -> Self {
        // Sets the hit record normal vector.
        // NOTE: the parameter `outward_normal` is assumed to have unit length.
        self.font_face = Vec3::dot(ray.direction(), &outward_normal) < 0.0;
        self.normal = if self.font_face {
            outward_normal
        } else {
            -outward_normal
        };
        self
    }
}
pub trait Hittable: Send + Sync {
    fn hit(&self, r: &Ray<Point3, Direction3>, t_interval: Interval) -> Option<HitRecord>;
}

pub struct HittableList {
    pub objects: Vec<Arc<dyn Hittable>>,
}

impl HittableList {
    pub fn new() -> Self {
        Self { objects: vec![] }
    }
    pub fn add(&mut self, object: Arc<dyn Hittable>) {
        self.objects.push(object);
    }
    pub fn clear(&mut self) {
        self.objects.clear();
    }
}

impl Hittable for HittableList {
    fn hit(&self, r: &Ray<Point3, Direction3>, t_interval: Interval) -> Option<HitRecord> {
        let mut closest_so_far = t_interval.max();
        self.objects
            .iter()
            .filter_map(|object| {
                object
                    .hit(r, Interval::from(t_interval.min(), closest_so_far))
                    .map(|hit| {
                        closest_so_far = hit.t;
                        hit
                    })
            })
            .last()
    }
}
