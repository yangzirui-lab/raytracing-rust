use crate::{
    color::Color3, direction::Direction3, hittable::HitRecord, point::Point3, ray::Ray,
    util::random_f64, vec3::Vec3,
};

pub trait Material: Send + Sync {
    fn scatter(
        &self,
        r_in: &Ray<Point3, Direction3>,
        hit_record: &HitRecord,
    ) -> Option<(Color3, Ray<Point3, Direction3>)>;
}

pub struct Lambertian {
    albedo: Color3,
}

impl Lambertian {
    pub fn new(albedo: Color3) -> Self {
        Self { albedo }
    }
}

impl Material for Lambertian {
    fn scatter(
        &self,
        _: &Ray<Point3, Direction3>,
        hit_record: &HitRecord,
    ) -> Option<(Color3, Ray<Point3, Direction3>)> {
        let mut scatter_direction =
            Direction3::from(hit_record.normal + Vec3::random_unit_vector());
        if scatter_direction.near_zero() {
            scatter_direction = Direction3::from(hit_record.normal);
        }
        Some((self.albedo, Ray::new(hit_record.p, scatter_direction)))
    }
}

pub struct Metal {
    albedo: Color3,
    fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Color3, fuzz: f64) -> Self {
        Self {
            albedo,
            fuzz: fuzz.clamp(0., 1.), // 限制 fuzz 在 [0, 1] 范围内
        }
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        r_in: &Ray<Point3, Direction3>,
        hit_record: &HitRecord,
    ) -> Option<(Color3, Ray<Point3, Direction3>)> {
        // 计算反射方向
        let reflected = Vec3::reflect(r_in.direction(), &hit_record.normal);

        // 添加 fuzz 模糊：在单位球内随机采样并缩放
        let mut scattered_direction = reflected + self.fuzz * Vec3::random_unit_vector();

        // 如果结果接近零，使用反射方向
        if scattered_direction.near_zero() {
            scattered_direction = reflected;
        }

        // 归一化散射方向
        let scattered_direction = Vec3::unit_vector(&scattered_direction);
        let scattered = Ray::new(hit_record.p, Direction3::from(scattered_direction));

        Some((self.albedo, scattered))
    }
}

pub struct Dielectric {
    refraction_index: f64,
}

impl Dielectric {
    pub fn new(refraction_index: f64) -> Self {
        Dielectric { refraction_index }
    }

    pub fn reflectance(cosine: f64, ref_idx: f64) -> f64 {
        let r0 = ((1.0 - ref_idx) / (1.0 + ref_idx)).powi(2);
        r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
    }
}

impl Material for Dielectric {
    fn scatter(
        &self,
        r_in: &Ray<Point3, Direction3>,
        hit_record: &HitRecord,
    ) -> Option<(Color3, Ray<Point3, Direction3>)> {
        let ri = if hit_record.font_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };
        let unit_direction = Vec3::unit_vector(r_in.direction());
        let cos_theta = Vec3::dot(&(-unit_direction), &hit_record.normal).min(1.0);
        let sin_theta = f64::sqrt(1.0 - f64::powi(cos_theta, 2));

        let cannot_refract = ri * sin_theta > 1.0;
        let direction_vec3 = if cannot_refract || Self::reflectance(cos_theta, ri) > random_f64() {
            Vec3::reflect(&unit_direction, &hit_record.normal)
        } else {
            Vec3::refract(&unit_direction, &hit_record.normal, ri)
        };

        let scattered = Ray::new(hit_record.p, Direction3::from(direction_vec3));
        Some((Color3::new_from_rgb(1.0, 1.0, 1.0), scattered))
    }
}
