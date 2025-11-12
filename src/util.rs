use std::f64::consts::PI;

use rand::random;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

pub fn random_f64() -> f64 {
    random::<f64>()
}

pub fn rand_f64_in(min: f64, max: f64) -> f64 {
    min + random::<f64>() * (max - min)
}
