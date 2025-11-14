pub mod camera;
pub mod color;
pub mod direction;
pub mod hittable;
pub mod interval;
pub mod material;
pub mod objects;
pub mod point;
pub mod ray;
pub mod util;
pub mod vec3;

// 重导出常用的公共类型
pub use camera::Camera;
pub use color::Color3;
pub use hittable::{HitRecord, Hittable, HittableList};
pub use material::{Dielectric, Lambertian, Material, Metal};
pub use objects::Sphere;
pub use point::Point3;
pub use vec3::Vec3;

pub use std::sync::Arc;
