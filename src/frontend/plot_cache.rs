use colorgrad::Gradient;
use egui::Color32;
use egui_plot::PlotPoint;
use crate::backend::simulation::simulation_field::SimulationField;

pub struct PlotCache {
    pub texture: egui::TextureHandle,
    pub colorbar: egui::TextureHandle,
    pub center: PlotPoint,
    pub size: egui::Vec2,
    pub z_min: f64,
    pub z_max: f64,
}


impl PlotCache {
    pub fn new(
        ctx: &egui::Context,
        id: &str,
        field: SimulationField,
    ) -> Self {
        let nx = field.width();
        let ny = field.height();
        let zs = field.zs();

        // Gradient for color extraction through normalized z value
        let grad = colorgrad::preset::turbo();

        // Percentile based Z extrema extraction
        let mut finite_zs: Vec<f64> = zs.iter().copied().filter(|z| z.is_finite()).collect();
        finite_zs.sort_by(|a, b| a.total_cmp(b));

        let z_min = finite_zs[(finite_zs.len() as f64 * 0.001) as usize];
        let z_max = finite_zs[(finite_zs.len() as f64 * 0.999) as usize];
        let z_diff = (z_max - z_min).max(1e-12);

        let bar_height = 256;
        let bar_pixels: Vec<Color32> = (0..bar_height)
            .map(|i| {
                let t = 1.0 - (i as f32 / (bar_height - 1) as f32);
                let [r, g, b, _] = grad.at(t).to_rgba8();
                Color32::from_rgb(r, g, b)
            })
            .collect();

        let colorbar = ctx.load_texture(
            format!("{id}_colorbar"),
            egui::ColorImage::new([1, bar_height], bar_pixels),
            egui::TextureOptions::LINEAR,
        );

        // Ensure texture has the Y axis mapped correctly
        let y_ascending = field.ys().first() < field.ys().last();

        let mut pixels = vec![Color32::TRANSPARENT; field.len()];



        // Iterate through y values
        for iy in 0..ny {
            let y = if y_ascending { ny - 1 - iy } else { iy };

            // Iterate through x values
            for ix in 0..nx {
                // Get the z value
                let (_, _, z) = field.get((iy, ix));

                // Value is finite
                if z.is_finite() {
                    // Normalize it to evaluate its colo
                    let t = ((z - z_min) / z_diff).clamp(0.0, 1.0) as f32;

                    // Sample the gradient
                    let [r, g, b, _] = grad.at(t).to_rgba8();
                    pixels[y * nx + ix] = Color32::from_rgb(r, g, b);
                }
            }
        }

        let image = egui::ColorImage::new([nx, ny], pixels);

        let texture = ctx.load_texture(
            id, image, egui::TextureOptions::LINEAR,
        );

        // This is to position the texture
        let x_min = field.xs()[0];
        let x_max = field.xs()[nx - 1];
        let y_min = field.ys()[0];
        let y_max = field.ys()[field.len() - 1];

        Self {
            texture,
            colorbar,
            center: PlotPoint::new((x_min + x_max) * 0.5, (y_min + y_max) * 0.5),
            size: egui::Vec2::new((x_max - x_min) as f32, (y_max - y_min) as f32),
            z_min,
            z_max,
        }
    }
}