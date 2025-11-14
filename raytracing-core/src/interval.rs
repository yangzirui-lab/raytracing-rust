pub struct Interval {
    min: f64,
    max: f64,
}

impl Interval {
    pub fn new() -> Self {
        Interval {
            min: f64::INFINITY,
            max: -f64::INFINITY,
        }
    }

    pub fn from(min: f64, max: f64) -> Self {
        Interval { min, max }
    }

    pub fn empty() -> Self {
        Self::from(-f64::INFINITY, f64::INFINITY)
    }

    pub fn universe() -> Self {
        Self::from(-f64::INFINITY, f64::INFINITY)
    }

    pub fn min(&self) -> f64 {
        self.min
    }

    pub fn max(&self) -> f64 {
        self.max
    }

    pub fn contains(&self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }

    pub fn surrounds(&self, x: f64) -> bool {
        self.min < x && x < self.max
    }

    pub fn clamp(&self, x: f64) -> f64 {
        if self.min > x {
            self.min
        } else if self.max < x {
            self.max
        } else {
            x
        }
    }
}
