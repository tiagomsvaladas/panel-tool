use crate::backend::structs::vector2::Vector2;

/// Cached panel values.
#[derive(Debug, Clone)]
pub struct Panel {
    p1: Vector2,
    p2: Vector2,

    // Cached values
    normal: Vector2, // CW rotation
    midpoint: Vector2,
    length: f64,
    c: f64, // cosine of the angle with the x-axis
    s: f64, // sine of the angle with the x-axis
}

#[allow(dead_code)]
impl Panel {
    pub fn new(p1: Vector2, p2: Vector2) -> Self {
        let l = p1.distance(p2);

        let (c, s) = p1.angle_cos_sin(p2);
        let n = Vector2::new(s, -c);

        let m = (p1 + p2) * 0.5;

        Self {
            p1,
            p2,
            normal: n,
            midpoint: m,
            c,
            s,
            length: l,
        }
    }

    // region Getters
    #[inline(always)]
    pub const fn p1(&self) -> Vector2 {
        self.p1
    }

    #[inline(always)]
    pub const fn p2(&self) -> Vector2 {
        self.p2
    }

    #[inline(always)]
    pub const fn normal(&self) -> Vector2 {
        self.normal
    }

    #[inline(always)]
    pub const fn midpoint(&self) -> Vector2 {
        self.midpoint
    }

    #[inline(always)]
    pub const fn length(&self) -> f64 {
        self.length
    }

    #[inline(always)]
    pub const fn cos(&self) -> f64 {
        self.c
    }

    #[inline(always)]
    pub const fn sin(&self) -> f64 {
        self.s
    }
    // endregion

    /// Transform a point from global space to local panel space [(0, 0) to (1, 0)].
    pub fn point_global_to_local(&self, p: Vector2) -> Vector2 {
        // Offset
        let pt = p - self.p1;

        // Inverse rotation by theta
        let x = pt.y * self.s + pt.x * self.c;
        let y = pt.y * self.c - pt.x * self.s;

        // Scale
        Vector2::new(x / self.length, y / self.length)
    }

    /// Transform a vector from local space [(0, 0) to (1, 0)] to global space.
    pub fn vector_local_to_global(&self, v: Vector2) -> Vector2 {
        // Rotation by the panels angle
        Vector2::new(v.x * self.c - v.y * self.s, v.x * self.s + v.y * self.c)
    }
}
