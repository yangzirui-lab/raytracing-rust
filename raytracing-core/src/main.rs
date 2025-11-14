use raytracing_core::{
    camera::Camera,
    color::Color3,
    hittable::HittableList,
    material::{Dielectric, Lambertian, Material, Metal},
    objects::Sphere,
    point::Point3,
    util::{rand_f64_in, random_f64},
    vec3::Vec3,
};
use std::{io::Result, sync::Arc};

fn main() -> Result<()> {
    // World
    let mut world = HittableList::new();
    let ground_material = Arc::new(Lambertian::new(Color3::new_from_rgb(0.5, 0.5, 0.5)));
    world.add(Arc::new(Sphere::new(
        Point3::new(0., -1000., 0.),
        1000.,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = random_f64();
            let center = Point3::new(
                a as f64 + 0.9 * random_f64(),
                0.2,
                b as f64 + 0.9 * random_f64(),
            );
            if (*center - Vec3::from(4., 0.2, 0.)).len() <= 0.9 {
                continue;
            }
            // diffuse
            let sphere_material: Arc<dyn Material> = if choose_mat < 0.8 {
                let albedo = Vec3::random() * Vec3::random();
                Arc::new(Lambertian::new(Color3::new_from_vec3(albedo)))
            // metal
            } else if choose_mat < 0.95 {
                let albedo = Vec3::random_in(0.5, 1.);
                let fuzz = rand_f64_in(0., 0.5);
                Arc::new(Metal::new(Color3::new_from_vec3(albedo), fuzz))
            // dielectric glass
            } else {
                Arc::new(Dielectric::new(1.5))
            };
            world.add(Arc::new(Sphere::new(center, 0.2, sphere_material)));
        }
    }

    // large sphere
    let material1 = Arc::new(Dielectric::new(1.5));
    world.add(Arc::new(Sphere::new(
        Point3::new(0., 1., 0.),
        1.0,
        material1,
    )));
    let material2 = Arc::new(Lambertian::new(Color3::new_from_rgb(0.4, 0.2, 0.1)));
    world.add(Arc::new(Sphere::new(
        Point3::new(-4., 1., 0.),
        1.0,
        material2,
    )));
    let material3 = Arc::new(Metal::new(Color3::new_from_rgb(0.7, 0.6, 0.5), 0.0));
    world.add(Arc::new(Sphere::new(
        Point3::new(4., 1., 0.),
        1.0,
        material3,
    )));

    let camera = Camera::new()
        .with_aspect_ratio(16.0 / 9.0)
        .with_image_width(1200)
        .with_samples_per_pixel(10)
        .with_max_depth(10)
        .with_vfov(20.0)
        .with_look_from(Point3::new(13., 2., 3.))
        .with_look_at(Point3::new(0., 0., 0.))
        .with_vup(Vec3::from(0., 1., 0.))
        .with_defocus_angle(0.6)
        .with_focus_distance(10.0);

    camera.render(&world)
}
