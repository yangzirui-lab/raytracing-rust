use std::sync::Arc;

use crate::{
    direction::Direction3,
    hittable::{HitRecord, Hittable},
    interval::Interval,
    material::Material,
    point::Point3,
    ray::Ray,
    vec3::Vec3,
};

#[derive(Clone)]
pub struct Sphere {
    center: Point3,
    radius: f64,
    mat: Arc<dyn Material>,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, mat: Arc<dyn Material>) -> Self {
        // TODO: Initialize the material pointer `mat`.
        Self {
            center,
            radius: radius.max(0.0),
            mat,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray<Point3, Direction3>, t_interval: Interval) -> Option<HitRecord> {
        let Self {
            center,
            radius,
            mat,
        } = self.clone();
        let center: Point3 = center;
        let radius = radius;
        let oc = *center - ray.origin();
        let a = ray.direction().len_square();
        let half_b: f64 = Vec3::dot(ray.direction(), &oc);
        let c = oc.len_square() - radius.powi(2);
        let discriminant = half_b.powi(2) - a * c;

        if discriminant <= 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();
        // Find the nearest root that lies in the acceptable range.
        let mut root = (half_b - sqrt_d) / a;
        if !t_interval.surrounds(root) {
            root = (half_b + sqrt_d) / a;
            if !t_interval.surrounds(root) {
                return None;
            }
        }
        let hit_point = Point3(ray.at(root));
        let outward_normal = (*hit_point - *center) / radius;
        let hit_record = HitRecord {
            p: hit_point,
            normal: outward_normal,
            t: root,
            font_face: true,
            mat: Some(mat),
        }
        .with_face_normal(ray, outward_normal);
        Some(hit_record)
    }
}
