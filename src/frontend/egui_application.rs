use crate::backend::application::Application;
use crate::backend::structs::airfoil::Airfoil;
use crate::backend::structs::vector2::Vector2;
use egui_plot::{Arrows, PlotImage, PlotPoint, PlotPoints, Polygon};
use std::f64::consts::PI;
use crate::frontend::field_plot_cache::FieldPlotCache;

pub struct EguiApplication {
    app: Application,

    last_error_message: Option<String>,

    plot_cache: Option<FieldPlotCache>,

    // Airfoil
    naca_code: u16,
    num_points: usize,

    // Freestream
    angle_of_attack: f64, // degrees

    // Plot parameters
    vector_scale: f64,
    vector_stride: usize,
}

impl Default for EguiApplication {
    fn default() -> Self {
        Self {
            app: Application::default(),
            last_error_message: None,
            plot_cache: None,

            naca_code: 4412,
            num_points: 100,

            angle_of_attack: 3.0,

            vector_scale: 0.1,
            vector_stride: 4,
        }
    }
}

impl EguiApplication {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    /// Takes a result, and if it's an error, set the message.
    pub fn catch_error(&mut self, result: anyhow::Result<()>) {
        if let Err(err) = result {
            self.last_error_message = Some(format!("{}", err));
        }
    }

    pub fn set_error(&mut self, err: anyhow::Error) {
        self.last_error_message = Some(format!("{}", err));
    }

    /// Auxiliary function for zero cost conversion from Point to PlotPoints.
    fn points_to_plot_points(points: &[Vector2]) -> PlotPoints<'_> {
        // Ensure memory layout matches at compile time
        const _: () = assert!(size_of::<Vector2>() == size_of::<PlotPoint>());
        const _: () = assert!(align_of::<Vector2>() == align_of::<PlotPoint>());

        // Conversion with assured safety
        let pts = unsafe {
            std::slice::from_raw_parts(points.as_ptr() as *const PlotPoint, points.len())
        };

        PlotPoints::Borrowed(pts)
    }

    fn error_dialog(&mut self, ui: &mut egui::Ui) {
        if self.last_error_message.is_some() {
            let mut open = true;

            // Create error window
            egui::Window::new("Error")
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ui, |ui| {
                    // Show error message
                    ui.label(self.last_error_message.clone().unwrap());

                    // Button to close
                    if ui.button("Ok").clicked() {
                        self.last_error_message = None;
                    }
                });

            // When the window is closed, clear the error message
            if !open {
                self.last_error_message = None;
            }
        }
    }
}

impl eframe::App for EguiApplication {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.columns(2, |cols| {
                // Airfoil plot
                egui_plot::Plot::new("airfoil")
                    .data_aspect(1.0) // axis equal
                    .x_axis_label("x/c")
                    .y_axis_label("y/c")
                    .default_x_bounds(-0.5, 1.5)
                    .allow_drag(false)
                    .show(&mut cols[0], |ui| {
                        if let Some(cache) = &self.plot_cache {
                            ui.image(PlotImage::new(
                                "pressure_coefficient",
                                cache.texture.id(),
                                cache.center,
                                cache.size,
                            ));

                            let arrows = Arrows::new(
                                "velocity_field",
                                PlotPoints::new(cache.points.clone()),
                                PlotPoints::new(cache.points_with_vector.clone()),
                            )
                                .color(egui::Color32::WHITE);

                            ui.arrows(arrows);
                        }

                        // Point slice
                        let pts = self.app.get_curr_airfoil_points();

                        // PlotPoint slice
                        let plot_pts = Self::points_to_plot_points(pts);

                        // Airfoil polygon
                        let polygon = Polygon::new("Airfoil", plot_pts)
                            .width(0.0)
                            .fill_color(egui::Color32::from_rgb(100, 150, 250));

                        // Draw
                        ui.polygon(polygon);
                    });

                // Control panel for airfoil parameters
                cols[1].heading("Airfoil parameters");

                cols[1].columns(2, |cols| {
                    cols[0].label("4-Digit NACA code:");

                    // Formatter to have always 4 digits
                    cols[1].add(
                        egui::DragValue::new(&mut self.naca_code)
                            .range(0..=9999)
                            .custom_formatter(|n, _| format!("{:04}", n as i64)),
                    );
                });

                cols[1].columns(2, |cols| {
                    cols[0].label("Number of points:");

                    cols[1].add(
                        egui::DragValue::new(&mut self.num_points)
                            .range(Airfoil::MIN_POINTS..=usize::MAX),
                    );
                });

                cols[1].columns(2, |cols| {
                    // Drop the airfoil (application call)
                    if cols[0].button("Clear").clicked() {
                        self.app.reset();
                        self.plot_cache = None;
                    }

                    // Generate button (application call)
                    if cols[1].button("Generate").clicked() {
                        let res = self
                            .app
                            .airfoil_from_naca_code(self.naca_code, self.num_points);

                        self.catch_error(res);
                    }
                });

                cols[1].separator();
                // Control panel for freestream
                cols[1].heading("Freestream parameters");

                cols[1].columns(2, |cols| {
                    cols[0].label("Angle of attack (deg):");

                    cols[1].add(egui::DragValue::new(&mut self.angle_of_attack).range(-180.0..=180.0));
                });

                cols[1].separator();

                if cols[1].button("Run simulation").clicked() {
                    let res = self.app.run_simulation(self.angle_of_attack * PI / 180.0);

                    // Request results
                    if res.is_ok() {
                        let res = self.app.create_last_sim_vel_field();

                        match res {
                            Ok(fields) => {
                                self.plot_cache = Some(FieldPlotCache::new(cols[1].ctx(), fields, self.vector_scale, self.vector_stride));
                            }
                            Err(err) => {self.set_error(err);}
                        }

                    }

                    self.catch_error(res);
                }

                cols[1].separator();
                cols[1].heading("Plot parameters");

                cols[1].columns(2, |cols| {
                    cols[0].label("Vector scale:");

                    cols[1].add(
                        egui::DragValue::new(&mut self.vector_scale)
                            .speed(0.005)
                            .range(0.001..=5.0),
                    );
                });

                cols[1].columns(2, |cols| {
                    cols[0].label("Vector stride:");

                    cols[1].add(
                        egui::DragValue::new(&mut self.vector_stride).range(1..=64),
                    );
                });

                cols[1].separator();
            });

            self.error_dialog(ui);
        });
    }
}