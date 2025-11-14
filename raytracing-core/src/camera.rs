use crate::{
    color::{Color3, P3Color},
    direction::Direction3,
    hittable::{Hittable, HittableList},
    interval::Interval,
    point::Point3,
    ray::Ray,
    util::degrees_to_radians,
    vec3::Vec3,
};
use indicatif::ProgressBar;
use rand::random;
use rayon::prelude::*;
use std::fs;
use std::io::{BufWriter, Result, Write};
use std::sync::{Arc, Mutex};

// Default constants
const DEFAULT_IMAGE_WIDTH: usize = 100;
const DEFAULT_ASPECT_RATIO: f64 = 1.0;
const DEFAULT_SAMPLES_PER_PIXEL: usize = 10;
const DEFAULT_MAX_DEPTH: usize = 10;
const DEFAULT_VIEWPORT_HEIGHT: f64 = 2.0;
const DEFAULT_FILENAME: &str = "first-threaded.ppm";
const DEFAULT_VFOV: f64 = 90.0;
const DEFAULT_DEFOCUS_ANGLE: f64 = 0.;
const DEFAULT_FOCUS_DISTANCE: f64 = 10.0;

// Ray tracing constants
const MIN_RAY_DISTANCE: f64 = 0.001; // Avoid shadow acne
const SKY_COLOR_START: Vec3 = Vec3(1.0, 1.0, 1.0);
const SKY_COLOR_END: Vec3 = Vec3(0.5, 0.7, 1.0);

/// A camera for rendering 3D scenes using ray tracing.
pub struct Camera {
    // User-configurable parameters
    image_width: usize,
    aspect_ratio: f64,
    samples_per_pixel: usize,
    max_depth: usize,
    center: Point3,
    vfov: f64,
    look_from: Point3,
    look_at: Point3,
    vup: Vec3,

    // Defocus blur parameters
    defocus_angle: f64,
    focus_dist: f64,

    // Computed parameters (calculated from user settings)
    image_height: usize,
    pixel00_loc: Vec3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    pixel_samples_scale: f64,
    viewport_height: f64,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}

impl Camera {
    /// Creates a new camera with default settings.
    pub fn new() -> Self {
        let mut camera = Self {
            image_width: DEFAULT_IMAGE_WIDTH,
            aspect_ratio: DEFAULT_ASPECT_RATIO,
            samples_per_pixel: DEFAULT_SAMPLES_PER_PIXEL,
            max_depth: DEFAULT_MAX_DEPTH,
            viewport_height: DEFAULT_VIEWPORT_HEIGHT,
            center: Point3::new(0., 0., 0.),
            vfov: DEFAULT_VFOV,
            look_from: Point3::new(0., 0., 0.),
            look_at: Point3::new(0., 0., -1.),
            vup: Vec3::from(0., 1., 0.),
            defocus_angle: DEFAULT_DEFOCUS_ANGLE,
            focus_dist: DEFAULT_FOCUS_DISTANCE,
            // Computed parameters (will be calculated)
            image_height: 0,
            pixel00_loc: Vec3::new(),
            pixel_delta_u: Vec3::new(),
            pixel_delta_v: Vec3::new(),
            pixel_samples_scale: 1.0,
            defocus_disk_u: Vec3::new(),
            defocus_disk_v: Vec3::new(),
        };
        camera.recompute_geometry();
        camera
    }

    // Builder pattern methods

    /// Sets the image width in pixels.
    pub fn with_image_width(mut self, width: usize) -> Self {
        self.image_width = width;
        self.recompute_geometry();
        self
    }

    /// Sets the aspect ratio (width/height).
    pub fn with_aspect_ratio(mut self, ratio: f64) -> Self {
        self.aspect_ratio = ratio;
        self.recompute_geometry();
        self
    }

    /// Sets the number of samples per pixel for anti-aliasing.
    pub fn with_samples_per_pixel(mut self, samples: usize) -> Self {
        self.samples_per_pixel = samples;
        self.pixel_samples_scale = 1.0 / samples as f64;
        self
    }

    /// Sets the maximum ray bounce depth.
    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// Sets the vertical field of view in degrees.
    pub fn with_vfov(mut self, vfov: f64) -> Self {
        self.vfov = vfov;
        self.recompute_geometry();
        self
    }

    /// Sets the look from position.
    pub fn with_look_from(mut self, look_from: Point3) -> Self {
        self.look_from = look_from;
        self.recompute_geometry();
        self
    }

    /// Sets the look at position.
    pub fn with_look_at(mut self, look_at: Point3) -> Self {
        self.look_at = look_at;
        self.recompute_geometry();
        self
    }

    /// Sets the vertical up vector.
    pub fn with_vup(mut self, vup: Vec3) -> Self {
        self.vup = vup;
        self.recompute_geometry();
        self
    }

    /// Sets the defocus angle.
    pub fn with_defocus_angle(mut self, defocus_angle: f64) -> Self {
        self.defocus_angle = defocus_angle;
        self.recompute_geometry();
        self
    }

    /// Sets the focus distance.
    pub fn with_focus_distance(mut self, focus_distance: f64) -> Self {
        self.focus_dist = focus_distance;
        self.recompute_geometry();
        self
    }

    /// Renders the scene to a PPM file.
    pub fn render(&self, world: &HittableList) -> Result<()> {
        self.render_to_file(world, DEFAULT_FILENAME)
    }

    /// Renders the scene to a specified file.
    pub fn render_to_file(&self, world: &HittableList, filename: &str) -> Result<()> {
        let file = fs::File::create(filename)?;
        let mut writer = BufWriter::new(file);

        // Write PPM header
        writeln!(writer, "P3")?;
        writeln!(writer, "{} {}", self.image_width, self.image_height)?;
        writeln!(writer, "255")?;

        // Initialize progress bar (thread-safe)
        let total_pixels = (self.image_width * self.image_height) as u64;
        let progress_bar = Arc::new(Mutex::new(ProgressBar::new(total_pixels)));

        // Parallel render rows, maintaining row order
        let rows: Vec<Vec<Color3>> = (0..self.image_height)
            .into_par_iter()
            .map(|row| {
                let mut row_colors = Vec::with_capacity(self.image_width);
                for col in 0..self.image_width {
                    let pixel_color = self.sample_pixel(col, row, world);
                    let color = Color3::new_from_vec3(pixel_color * self.pixel_samples_scale);
                    row_colors.push(color);

                    // Update progress bar (thread-safe)
                    if let Ok(pb) = progress_bar.lock() {
                        pb.inc(1);
                    }
                }
                row_colors
            })
            .collect();

        // Write pixels in order (rows are already ordered)
        for row_colors in rows {
            for color in row_colors {
                write!(writer, "{}", color.format_gamma_corrected())?;
            }
        }

        // Finish progress bar
        if let Ok(pb) = progress_bar.lock() {
            pb.finish();
        }
        writer.flush()?;
        Ok(())
    }

    /// Samples a single pixel by casting multiple rays.
    fn sample_pixel(&self, col: usize, row: usize, world: &HittableList) -> Vec3 {
        (0..self.samples_per_pixel)
            .map(|_| {
                let ray = self.get_ray(col, row);
                Self::ray_color(&ray, self.max_depth, world)
            })
            .reduce(|a, b| a + b)
            .unwrap_or_else(Vec3::new)
    }

    /// Computes the color for a ray by recursively tracing through the scene.
    fn ray_color(ray: &Ray<Point3, Direction3>, depth: usize, world: &HittableList) -> Vec3 {
        // If we've exceeded the ray bounce limit, no more light is gathered
        if depth == 0 {
            return Vec3::new();
        }

        world
            .hit(ray, Interval::from(MIN_RAY_DISTANCE, f64::INFINITY))
            .and_then(|hit_record| {
                hit_record.mat.as_ref().and_then(|mat| {
                    mat.scatter(ray, &hit_record)
                        .map(|(attenuation, scattered)| {
                            *attenuation * Self::ray_color(&scattered, depth - 1, world)
                        })
                })
            })
            .unwrap_or_else(|| Self::sky_color(ray))
    }

    /// Computes the sky background color based on ray direction.
    fn sky_color(ray: &Ray<Point3, Direction3>) -> Vec3 {
        let unit_direction = Vec3::unit_vector(ray.direction());
        // Map y component from [-1, 1] to [0, 1]
        let t = 0.5 * (unit_direction.1 + 1.0);
        // Linear interpolation between white and blue
        (1.0 - t) * SKY_COLOR_START + t * SKY_COLOR_END
    }

    /// Generates a ray for a specific pixel with anti-aliasing offset.
    ///
    /// # Arguments
    /// * `col` - Column index of the pixel
    /// * `row` - Row index of the pixel
    fn get_ray(&self, col: usize, row: usize) -> Ray<Point3, Direction3> {
        // Get random offset within pixel square for anti-aliasing
        let offset = Self::sample_square();

        // Calculate the position of the sample point in world space
        let pixel_sample = self.pixel00_loc
            + (col as f64 + offset.0) * self.pixel_delta_u
            + (row as f64 + offset.1) * self.pixel_delta_v;

        // Create ray from camera center through the sample point
        let ray_origin = if self.defocus_angle <= 0. {
            self.center
        } else {
            self.defocus_disk_sample()
        };
        let ray_direction = Direction3::from(pixel_sample - *ray_origin);

        Ray::new(ray_origin, ray_direction)
    }

    /// Returns a random offset within a unit square centered at origin.
    /// Used for anti-aliasing by randomly sampling within each pixel.
    fn sample_square() -> Vec3 {
        Vec3::from(random::<f64>() - 0.5, random::<f64>() - 0.5, 0.0)
    }

    /// Recomputes the camera's internal geometry after parameter changes.
    /// This calculates image height, viewport dimensions, and pixel sampling parameters.
    fn recompute_geometry(&mut self) {
        // Update pixel samples scale factor
        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;

        self.center = self.look_from;
        let w = Vec3::unit_vector(&(*self.look_from - *self.look_at));
        let u = Vec3::unit_vector(&Vec3::cross(&self.vup, &w));
        let v = Vec3::cross(&w, &u);

        // Calculate image height from aspect ratio (minimum 1 pixel)
        self.image_height = ((self.image_width as f64) / self.aspect_ratio)
            .max(1.0)
            .floor() as usize;

        let theta = degrees_to_radians(self.vfov);
        let h = (theta / 2.0).tan();
        self.viewport_height = 2.0 * h * self.focus_dist;
        // Calculate viewport width to maintain actual aspect ratio
        let viewport_width =
            self.viewport_height * (self.image_width as f64) / (self.image_height as f64);

        // Define viewport edges as vectors
        // viewport_u: full width of viewport (horizontal)
        // viewport_v: full height of viewport (vertical, pointing down)
        let viewport_u = viewport_width * u;
        let viewport_v = self.viewport_height * -v;

        // Calculate pixel-to-pixel deltas
        self.pixel_delta_u = viewport_u / (self.image_width as f64);
        self.pixel_delta_v = viewport_v / (self.image_height as f64);

        // Calculate the position of the viewport's upper-left corner
        let focal_point = self.focus_dist * w;
        let viewport_upper_left = *self.center - focal_point - viewport_u / 2.0 - viewport_v / 2.0;

        // Calculate the location of the first pixel (pixel 0,0)
        // Offset by half a pixel to get to the center of the pixel
        self.pixel00_loc = viewport_upper_left + (self.pixel_delta_u + self.pixel_delta_v) * 0.5;

        // Calculate the defocus disk basis vectors
        let defocus_radius = self.focus_dist * (degrees_to_radians(self.defocus_angle / 2.0).tan());
        self.defocus_disk_u = defocus_radius * u;
        self.defocus_disk_v = defocus_radius * v;
    }

    fn defocus_disk_sample(&self) -> Point3 {
        // Returns a random point on the defocus disk
        let p = Vec3::random_in_unit_disk();
        Point3(*self.center + self.defocus_disk_u * p.0 + self.defocus_disk_v * p.1)
    }

    pub fn image_width(&self) -> usize {
        self.image_width
    }

    pub fn image_height(&self) -> usize {
        self.image_height
    }

    pub fn render_to_buffer(&self, world: &HittableList) -> Vec<u8> {
        let total_pixels = self.image_width * self.image_height;
        let mut buffer = Vec::with_capacity(total_pixels * 3);

        let rows: Vec<Vec<Color3>> = (0..self.image_height)
            .into_par_iter()
            .map(|row| {
                let mut row_colors = Vec::with_capacity(self.image_width);
                for col in 0..self.image_width {
                    let pixel_color = self.sample_pixel(col, row, world);
                    let color = Color3::new_from_vec3(pixel_color * self.pixel_samples_scale);
                    row_colors.push(color);
                }
                row_colors
            })
            .collect();

        for row_colors in rows {
            for color in row_colors {
                let Color3(Vec3(r, g, b)) = color.gamma_correct();
                let interval = Interval::from(0.0, 0.999);
                buffer.push((interval.clamp(r) * 255.99) as u8);
                buffer.push((interval.clamp(g) * 255.99) as u8);
                buffer.push((interval.clamp(b) * 255.99) as u8);
            }
        }
        buffer
    }
}
