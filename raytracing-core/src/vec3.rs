use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::util::{rand_f64_in, random_f64};

#[derive(Clone, Copy, Debug)]
pub struct Vec3(pub f64, pub f64, pub f64);

impl Vec3 {
    pub fn new() -> Self {
        Self(0., 0., 0.)
    }

    pub fn from(e0: f64, e1: f64, e2: f64) -> Self {
        Self(e0, e1, e2)
    }

    pub fn len_square(&self) -> f64 {
        Vec3::dot(self, self)
    }

    pub fn len(&self) -> f64 {
        self.len_square().sqrt()
    }

    pub fn cross(u: &Vec3, v: &Vec3) -> Vec3 {
        Vec3(
            u.1 * v.2 - u.2 * v.1,
            u.2 * v.0 - u.0 * v.2,
            u.0 * v.1 - u.1 * v.0,
        )
    }

    pub fn unit_vector(v: &Vec3) -> Vec3 {
        v / v.len()
    }

    pub fn random_unit_vector() -> Vec3 {
        loop {
            let p = Vec3::random_in(-1., 1.);
            let len_p = p.len_square();
            if 1e-160 < len_p && len_p <= 1. {
                return p / len_p.sqrt();
            }
        }
    }

    pub fn random_on_hemisphere(normal: &Vec3) -> Vec3 {
        let on_unit_sphere = Vec3::random_unit_vector();
        if Vec3::dot(&on_unit_sphere, normal) > 0. {
            on_unit_sphere
        } else {
            -on_unit_sphere
        }
    }

    pub fn dot(v: &Vec3, u: &Vec3) -> f64 {
        v.0 * u.0 + v.1 * u.1 + v.2 * u.2
    }

    pub fn random() -> Vec3 {
        Vec3::from(random_f64(), random_f64(), random_f64())
    }

    pub fn random_in(min: f64, max: f64) -> Vec3 {
        Vec3::from(
            rand_f64_in(min, max),
            rand_f64_in(min, max),
            rand_f64_in(min, max),
        )
    }

    pub fn near_zero(&self) -> bool {
        let s = 1e-8;
        self.0.abs() < s && self.1.abs() < s && self.2.abs() < s
    }

    pub fn reflect(v: &Vec3, n: &Vec3) -> Vec3 {
        v - 2.0 * Vec3::dot(v, n) * n
    }

    pub fn refract(uv: &Vec3, n: &Vec3, etai_over_etat: f64) -> Vec3 {
        let cos_theta = Vec3::dot(&(-uv), n).min(1.0);
        let r_out_perp = etai_over_etat * (uv + cos_theta * n);
        let r_out_parallel = -(1.0 - r_out_perp.len_square()).abs().sqrt() * n;
        r_out_perp + r_out_parallel
    }

    pub fn random_in_unit_disk() -> Vec3 {
        loop {
            let p = Vec3::from(rand_f64_in(-1., 1.), rand_f64_in(-1., 1.), 0.);
            if p.len_square() < 1. {
                return p;
            }
        }
    }
}

/// Implements a binary operator for `<op> Vec3`.
macro_rules! impl_op_vec3 {
    ($trait: ident, $method: ident, $op:tt) => {
        // op Vec3
        impl $trait for Vec3 {
            type Output = Vec3;
            fn $method (self) -> Self::Output {
                Vec3::from($op self.0, $op self.1, $op self.2)
            }
        }

        // op &Vec3
        impl $trait for &Vec3 {
            type Output = Vec3;
            fn $method (self) -> Self::Output {
                Vec3::from($op self.0, $op self.1, $op self.2)
            }
        }
    };
}

/// Implements a binary operator for `Vec3 <op> Vec3`.
macro_rules! impl_vec3_op {
    ($trait:ident, $method:ident, $op:tt) => {
        // &Vec3 op &Vec3
        impl $trait<&Vec3> for &Vec3 {
            type Output = Vec3;
            fn $method(self, rhs: &Vec3) -> Self::Output {
                Vec3::from(self.0 $op rhs.0, self.1 $op rhs.1, self.2 $op rhs.2)
            }
        }

        // Vec3 op Vec3
        impl $trait<Vec3> for Vec3 {
            type Output = Vec3;
            fn $method(self, rhs: Vec3) -> Self::Output {
                Vec3::from(self.0 $op rhs.0, self.1 $op rhs.1, self.2 $op rhs.2)
            }
        }

        // Vec3 op &Vec3
        impl $trait<&Vec3> for Vec3 {
            type Output = Vec3;
            fn $method(self, rhs: &Vec3) -> Self::Output {
                Vec3::from(self.0 $op rhs.0, self.1 $op rhs.1, self.2 $op rhs.2)
            }
        }

        // &Vec3 op Vec3
        impl $trait<Vec3> for &Vec3 {
            type Output = Vec3;
            fn $method(self, rhs: Vec3) -> Self::Output {
                Vec3::from(self.0 $op rhs.0, self.1 $op rhs.1, self.2 $op rhs.2)
            }
        }
    };
}

/// Implements a binary operator for `Vec3 <op> f64`.
macro_rules! impl_vec3_scalar_op {
    ($trait:ident, $method:ident, $op:tt) => {
        // Vec3 op f64
        impl $trait<f64> for Vec3 {
            type Output = Vec3;
            fn $method(self, rhs: f64) -> Self::Output {
                Vec3::from(self.0 $op rhs, self.1 $op rhs, self.2 $op rhs)
            }
        }

        // &Vec3 op f64
        impl $trait<f64> for &Vec3 {
            type Output = Vec3;
            fn $method(self, rhs: f64) -> Self::Output {
                Vec3::from(self.0 $op rhs, self.1 $op rhs, self.2 $op rhs)
            }
        }

        //  f64 op Vec3
        impl $trait<Vec3> for f64 {
            type Output = Vec3;
            fn $method(self, rhs: Vec3) -> Self::Output {
                Vec3::from(self $op rhs.0, self $op rhs.1, self $op rhs.2)
            }
        }

        //  f64 op &Vec3
        impl $trait<&Vec3> for f64 {
            type Output = Vec3;
            fn $method(self, rhs: &Vec3) -> Self::Output {
                Vec3::from(self $op rhs.0, self $op rhs.1, self $op rhs.2)
            }
        }
    };
}

impl_vec3_op!(Add, add, +);
impl_vec3_op!(Sub, sub, -);
impl_vec3_op!(Mul, mul, *);
impl_vec3_op!(Div, div, /);

impl_vec3_scalar_op!(Add, add, +);
impl_vec3_scalar_op!(Sub, sub, -);
impl_vec3_scalar_op!(Mul, mul, *);
impl_vec3_scalar_op!(Div, div, /);

impl_op_vec3!(Neg, neg, -);
