/// Flattened fields are X major (x varies sequentially)
pub struct SimulationField {
    width : usize,
    height : usize,
    xs : Box<[f64]>,
    ys : Box<[f64]>,
    zs : Box<[f64]>,
}

impl SimulationField {
    pub fn new<T>(width : usize, height : usize, xs : T, ys : T, zs : T) -> Self where T: Into<Box<[f64]>> {
        Self {
            width,
            height,
            xs : xs.into(),
            ys : ys.into(),
            zs : zs.into(),
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn len(&self) -> usize {
        self.xs.len()
    }

    pub fn xs(&self) -> &[f64] {
        &self.xs
    }

    pub fn ys(&self) -> &[f64] {
        &self.ys
    }

    pub fn zs(&self) -> &[f64] {
        &self.zs
    }

    pub fn get(&self, i: (usize, usize)) -> (f64, f64, f64) {
        let idx = i.1 + i.0 * self.width;

        (self.xs[idx], self.ys[idx], self.zs[idx])
    }
}
