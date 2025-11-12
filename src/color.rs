use crate::{interval::Interval, vec3::Vec3};
use std::ops::{Deref, DerefMut};

// Color constants for PPM format
const COLOR_SCALE: f64 = 255.99;
const COLOR_CLAMP_MIN: f64 = 0.0;
const COLOR_CLAMP_MAX: f64 = 0.999;
const GAMMA: f64 = 2.0; // Gamma correction factor

/// Represents an RGB color in 3D space.
///
/// The color components (r, g, b) are stored as floating-point values,
/// typically in the range [0.0, 1.0], though they can temporarily exceed
/// this range during intermediate calculations.
#[derive(Debug, Clone, Copy)]
pub struct Color3(pub Vec3);

impl Color3 {
    /// Creates a new black color (0, 0, 0).
    pub fn new() -> Color3 {
        Color3(Vec3::new())
    }

    /// Creates a color from a Vec3.
    pub fn new_from_vec3(vec3: Vec3) -> Color3 {
        Color3(vec3)
    }

    /// Creates a color from individual RGB components.
    ///
    /// # Arguments
    /// * `r` - Red component (0.0 to 1.0)
    /// * `g` - Green component (0.0 to 1.0)
    /// * `b` - Blue component (0.0 to 1.0)
    pub fn new_from_rgb(r: f64, g: f64, b: f64) -> Color3 {
        Color3(Vec3::from(r, g, b))
    }

    // Common color constants

    /// Black color (0, 0, 0)
    pub const BLACK: Color3 = Color3(Vec3(0.0, 0.0, 0.0));

    /// White color (1, 1, 1)
    pub const WHITE: Color3 = Color3(Vec3(1.0, 1.0, 1.0));

    /// Red color (1, 0, 0)
    pub const RED: Color3 = Color3(Vec3(1.0, 0.0, 0.0));

    /// Green color (0, 1, 0)
    pub const GREEN: Color3 = Color3(Vec3(0.0, 1.0, 0.0));

    /// Blue color (0, 0, 1)
    pub const BLUE: Color3 = Color3(Vec3(0.0, 0.0, 1.0));

    /// Sky blue color
    pub const SKY_BLUE: Color3 = Color3(Vec3(0.5, 0.7, 1.0));
}

// --- Default Implementation ---
impl Default for Color3 {
    fn default() -> Self {
        Self::new()
    }
}

// --- From/Into Implementations ---
impl From<Vec3> for Color3 {
    fn from(vec3: Vec3) -> Self {
        Color3(vec3)
    }
}

impl From<Color3> for Vec3 {
    fn from(color: Color3) -> Self {
        color.0
    }
}

impl From<(f64, f64, f64)> for Color3 {
    fn from((r, g, b): (f64, f64, f64)) -> Self {
        Color3::new_from_rgb(r, g, b)
    }
}

// --- Deref Implementations ---
// By implementing Deref, Color3 can be treated as &Vec3
impl Deref for Color3 {
    type Target = Vec3;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Color3 {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Trait for formatting colors in PPM (Portable Pixmap) format.
pub trait P3Color {
    /// Formats the color as a PPM color string.
    fn format(self) -> String;

    /// Formats the color with gamma correction applied.
    fn format_gamma_corrected(self) -> String;
}

impl P3Color for Color3 {
    /// Formats color as PPM format: "R G B\n" where each component is 0-255.
    fn format(self) -> String {
        let Color3(Vec3(r, g, b)) = self;
        let interval = Interval::from(COLOR_CLAMP_MIN, COLOR_CLAMP_MAX);

        format!(
            "{} {} {}\n",
            (interval.clamp(r) * COLOR_SCALE).floor() as u32,
            (interval.clamp(g) * COLOR_SCALE).floor() as u32,
            (interval.clamp(b) * COLOR_SCALE).floor() as u32
        )
    }

    /// Formats color with gamma correction (gamma = 2.0, i.e., square root).
    /// This provides more accurate color representation for display.
    fn format_gamma_corrected(self) -> String {
        let Color3(Vec3(r, g, b)) = self;
        let interval = Interval::from(COLOR_CLAMP_MIN, COLOR_CLAMP_MAX);

        // Apply gamma correction: raise to power of 1/gamma
        let r_corrected = r.powf(1.0 / GAMMA);
        let g_corrected = g.powf(1.0 / GAMMA);
        let b_corrected = b.powf(1.0 / GAMMA);

        format!(
            "{} {} {}\n",
            (interval.clamp(r_corrected) * COLOR_SCALE).floor() as u32,
            (interval.clamp(g_corrected) * COLOR_SCALE).floor() as u32,
            (interval.clamp(b_corrected) * COLOR_SCALE).floor() as u32
        )
    }
}

// Helper functions for color manipulation

impl Color3 {
    /// Applies gamma correction to the color (gamma = 2.0).
    ///
    /// Gamma correction adjusts the color values to account for the
    /// non-linear response of display devices.
    pub fn gamma_correct(self) -> Color3 {
        let Color3(Vec3(r, g, b)) = self;
        Color3::new_from_rgb(
            r.powf(1.0 / GAMMA),
            g.powf(1.0 / GAMMA),
            b.powf(1.0 / GAMMA),
        )
    }

    /// Clamps color components to the valid range [0.0, 1.0].
    pub fn clamp(self) -> Color3 {
        let Color3(Vec3(r, g, b)) = self;
        Color3::new_from_rgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
    }

    /// Linearly interpolates between two colors.
    ///
    /// # Arguments
    /// * `other` - The target color
    /// * `t` - Interpolation factor (0.0 = self, 1.0 = other)
    pub fn lerp(self, other: Color3, t: f64) -> Color3 {
        Color3((1.0 - t) * self.0 + t * other.0)
    }
}
