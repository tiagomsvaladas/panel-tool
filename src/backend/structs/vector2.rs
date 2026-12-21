use std::ops;

#[derive(Debug, Default, Copy, Clone)]
#[repr(C)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

impl Vector2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    // Point methods
    pub const fn squared_distance(self, other: Self) -> f64 {
        let x = self.x - other.x;
        let y = self.y - other.y;
        x * x + y * y
    }

    pub fn distance(self, other: Self) -> f64 {
        self.squared_distance(other).sqrt()
    }

    pub const fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// Angle from self to other point.
    pub fn angle(self, other: Self) -> f64 {
        let x = other.x - self.x;
        let y = other.y - self.y;
        y.atan2(x)
    }

    /// Calculates the cosine and sine of the angle from self to other efficiently.
    /// Returns (cosine, sine).
    pub fn angle_cos_sin(self, other: Self) -> (f64, f64) {
        let xdiff = other.x - self.x;
        let ydiff = other.y - self.y;

        let length = (xdiff * xdiff + ydiff * ydiff).sqrt();
        (xdiff / length, ydiff / length)
    }

    // Vector methods
    pub fn normalize(self) -> Self {
        self / self.norm()
    }

    /// Squared vector magnitude.
    pub const fn squared_norm(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    /// Vector magnitude.
    pub fn norm(self) -> f64 {
        self.squared_norm().sqrt()
    }

    /// Rotate by +90º in a right-handed coordinate system.
    pub const fn perpendicular(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn approx_eq(self, other: Self, eps: f64) -> bool {
        (self.x - other.x).abs() < eps && (self.y - other.y).abs() < eps
    }
}

impl ops::Add for Vector2 {
    type Output = Vector2;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl ops::AddAssign for Vector2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl ops::Sub for Vector2 {
    type Output = Vector2;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl ops::Mul<f64> for Vector2 {
    type Output = Vector2;

    fn mul(self, rhs: f64) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl ops::Div<f64> for Vector2 {
    type Output = Vector2;

    fn div(self, rhs: f64) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}
