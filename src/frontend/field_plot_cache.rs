use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use ndarray::Array2;
use crate::backend::simulation::simulation_fields::SimulationFields;

pub struct FieldPlotCache {
    pub center: egui_plot::PlotPoint,
    pub size: egui::Vec2,

    // Pressure coefficient colormap
    pub texture: TextureHandle,

    // Points of evaluation and the vector tips (Velocity field)
    pub points: Vec<[f64; 2]>,
    pub points_with_vector: Vec<[f64; 2]>,
}

impl FieldPlotCache {
    pub fn new(ctx: &egui::Context, fields : SimulationFields,
               scale: f64, stride: usize) -> Self {
        let x_min = *fields.x.first().unwrap_or(&0.0);
        let x_max = *fields.x.last().unwrap_or(&1.0);
        let y_min = *fields.y.first().unwrap_or(&0.0);
        let y_max = *fields.y.last().unwrap_or(&1.0);

        let center = egui_plot::PlotPoint::new(0.5 * (x_min + x_max), 0.5 * (y_min + y_max));
        let size = egui::vec2((x_max - x_min) as f32, (y_max - y_min) as f32);

        let texture = Self::field_texture(ctx, fields.cp, "pressure_coefficient", Some(-3.0), Some(1.0));

        // Create velocity field
        let (nx, ny) = fields.u.dim();
        let stride = stride.max(1);

        // Estimation of how many vectors will be displayed
        let approx_count = (nx / stride + 1) * (ny / stride + 1);

        let mut points = Vec::with_capacity(approx_count);
        let mut points_with_vector = Vec::with_capacity(approx_count);

        // Iterates through xs and ys
        for (i, &x) in fields.x.iter().enumerate().step_by(stride) {
            for (j, &y) in fields.y.iter().enumerate().step_by(stride) {

                // Read the vector
                let vx = fields.u[(i, j)];
                let vy = fields.v[(i, j)];

                // Skip NaNs and infinities
                if !vx.is_finite() || !vy.is_finite() { continue; }

                // Append
                points.push([x, y]);
                points_with_vector.push([x + vx * scale, y + vy * scale]);
            }
        }

        Self {
            texture,
            points,
            points_with_vector,
            center,
            size
        }
    }

    fn field_texture(ctx: &egui::Context, field : Array2<f64>, id : &'static str,
                     fix_min : Option<f64>, fix_max : Option<f64>) -> TextureHandle {
        let (nx, ny) = field.dim();

        // Flattened matrix
        let mut pixels = vec![Color32::TRANSPARENT; nx * ny];

        // Get max and min of the field
        let min = if let Some(m) = fix_min {
            m
        } else {
            field
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(f64::INFINITY, f64::min)
        };

        let max = if let Some(m) = fix_max {
            m
        } else {
            field
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(-f64::INFINITY, f64::max)
        };

        for j in 0..ny {
            // Flip Y axis and sample rows at Y instead of X
            let img_row = ny - 1 - j;
            for i in 0..nx {
                let val = field[(i, j)];

                // Normalize for color evaluation
                let t = (val - min) / (max - min);

                // Write pixel
                pixels[img_row * nx + i] = Self::colormap(t);
            }
        }

        let image = ColorImage::new([nx, ny], pixels);

        ctx.load_texture(id, image, TextureOptions::LINEAR)
    }

    // Color for a point from normalized value
    fn colormap(t: f64) -> Color32 {
        const STOPS: [[f64; 3]; 5] = [
            [0.267, 0.005, 0.329],
            [0.230, 0.322, 0.546],
            [0.128, 0.567, 0.551],
            [0.369, 0.789, 0.383],
            [0.993, 0.906, 0.144],
        ];

        let t = t.clamp(0.0, 1.0) * (STOPS.len() - 1) as f64;
        let idx = (t as usize).min(STOPS.len() - 2);
        let frac = t - idx as f64;

        let a = STOPS[idx];
        let b = STOPS[idx + 1];

        let r = a[0] + (b[0] - a[0]) * frac;
        let g = a[1] + (b[1] - a[1]) * frac;
        let bl = a[2] + (b[2] - a[2]) * frac;

        Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (bl * 255.0) as u8)
    }
}