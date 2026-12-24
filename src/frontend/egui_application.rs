use crate::backend::application::Application;
use crate::backend::structs::airfoil::NormalizedAirfoil;
use crate::backend::structs::vector2::Vector2;
use crate::frontend::simulated_results_cache::SimulationResultsCache;
use egui::text::LayoutJob;
use egui::{Align, Color32, FontId, TextFormat, TextStyle};
use egui_extras::{Column, TableBuilder};
use egui_plot::{PlotPoint, PlotPoints, Polygon};
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(PartialEq)]
enum SimulationMode {
    Single,
    Batch,
}

pub struct EguiApplication {
    app: Application,

    last_error_message: Option<String>,

    // Airfoil
    naca_code: u16,
    num_points: usize,

    airfoil_file_tx: Sender<Vec<u8>>,
    airfoil_file_rx: Receiver<Vec<u8>>,

    // Freestream
    angle_of_attack: f64, // degrees

    min_alpha: f64, // degrees
    max_alpha: f64, // degrees
    num_alpha: usize,

    selected_sim_mode: SimulationMode,

    simulation_cache: Option<SimulationResultsCache>,
}

impl Default for EguiApplication {
    fn default() -> Self {
        let (airfoil_file_tx, airfoil_file_rx) = channel();

        Self {
            app: Application::default(),
            last_error_message: None,
            naca_code: 4412,
            num_points: 100,

            airfoil_file_tx,
            airfoil_file_rx,
            angle_of_attack: 3.0,

            min_alpha: -3.0,
            max_alpha: 3.0,
            num_alpha: 10,

            selected_sim_mode: SimulationMode::Single,
            simulation_cache: None,
        }
    }
}

impl EguiApplication {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Default scaling is minuscule...
        _cc.egui_ctx.set_zoom_factor(1.15);

        Self::default()
    }

    /// Takes a result, and if it's an error, set the message.
    pub fn catch_error(&mut self, result: anyhow::Result<()>) {
        if let Err(err) = result {
            self.last_error_message = Some(format!("{}", err));
        }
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

    /// Label with subscript character
    fn subscript_label(ui: &mut egui::Ui, base: &str, sub: &str) {
        let base_font = TextStyle::Body.resolve(ui.style());
        let sub_font = FontId::new(base_font.size * 0.72, base_font.family.clone());
        let color = ui.visuals().text_color();

        let mut job = LayoutJob::default();
        job.append(
            base,
            0.0,
            TextFormat {
                font_id: base_font,
                color,
                valign: Align::Center,
                ..Default::default()
            },
        );
        job.append(
            sub,
            0.0,
            TextFormat {
                font_id: sub_font,
                color: Color32::TRANSPARENT,
                valign: Align::BOTTOM,
                ..Default::default()
            },
        );

        job.sections[1].format.color = color;

        ui.label(job);
    }

    /// UI for display the error dialog if an error occurred, and dismiss it.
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
        // Check if user opened a file for an airfoil
        if let Ok(bytes) = self.airfoil_file_rx.try_recv() {
            let res = self.app.airfoil_from_file(bytes.as_slice());

            if res.is_ok() {
                self.simulation_cache = None;
            }
            self.catch_error(res);
        }

        // Property view
        egui::Panel::right("inspector")
            .resizable(true)
            .default_size(280.0)
            .show(ui, |ui| {
                // region Control panel for airfoil parameters
                ui.heading("Airfoil parameters");

                ui.columns(2, |cols| {
                    cols[0].label("4-Digit NACA code:");

                    // Formatter to have always 4 digits
                    cols[1].add(
                        egui::DragValue::new(&mut self.naca_code)
                            .range(0..=9999)
                            .custom_formatter(|n, _| format!("{:04}", n as i64)),
                    );
                });

                ui.columns(2, |cols| {
                    cols[0].label("Number of points:");

                    cols[1].add(
                        egui::DragValue::new(&mut self.num_points)
                            .range(NormalizedAirfoil::MIN_POINTS..=usize::MAX),
                    );
                });

                ui.columns(3, |cols| {
                    if cols[0].button("Open...").clicked() {
                        let tx = self.airfoil_file_tx.clone();
                        let ctx = cols[0].ctx().clone();

                        let task = rfd::AsyncFileDialog::new().pick_file();

                        execute(async move {
                            if let Some(file) = task.await {
                                let bytes = file.read().await;

                                // Sends the bytes to the single receiver
                                let _ = tx.send(bytes);
                                ctx.request_repaint();
                            }
                        });
                    }

                    // Drop the airfoil (application call)
                    if cols[1].button("Clear").clicked() {
                        self.app.reset();
                        self.simulation_cache = None;
                    }

                    // Generate button (application call)
                    if cols[2].button("Generate").clicked() {
                        let res = self
                            .app
                            .airfoil_from_naca_code(self.naca_code, self.num_points);

                        if res.is_ok() {
                            self.simulation_cache = None;
                        }
                        self.catch_error(res);
                    }
                });
                // endregion

                ui.separator();

                // region Control panel for the simulation
                ui.heading("Simulation parameters");

                ui.horizontal(|ui| {
                    ui.radio_value(
                        &mut self.selected_sim_mode,
                        SimulationMode::Single,
                        "Single",
                    );
                    ui.radio_value(&mut self.selected_sim_mode, SimulationMode::Batch, "Batch");
                });

                match self.selected_sim_mode {
                    SimulationMode::Single => {
                        ui.columns(2, |cols| {
                            cols[0].label("Angle of attack [deg]:");

                            cols[1].add(
                                egui::DragValue::new(&mut self.angle_of_attack)
                                    .range(-180.0..=180.0),
                            );
                        });
                    }
                    SimulationMode::Batch => {
                        ui.columns(2, |cols| {
                            cols[0].label("Minimum angle of attack [deg]:");

                            cols[1].add(
                                egui::DragValue::new(&mut self.min_alpha).range(-180.0..=180.0),
                            );
                        });

                        ui.columns(2, |cols| {
                            cols[0].label("Maximum angle of attack [deg]:");

                            cols[1].add(
                                egui::DragValue::new(&mut self.max_alpha).range(-180.0..=180.0),
                            );
                        });

                        ui.columns(2, |cols| {
                            cols[0].label("Number of angles of attack:");

                            cols[1].add(
                                egui::DragValue::new(&mut self.num_alpha).range(0..=usize::MAX),
                            );
                        });
                    }
                }
                // endregion

                // region Simulation
                if ui.button("Run simulation").clicked() {
                    let res = match self.selected_sim_mode {
                        SimulationMode::Single => {
                            self.app.single_run(self.angle_of_attack.to_radians())
                        }
                        SimulationMode::Batch => self.app.batch_run(
                            self.min_alpha.to_radians(),
                            self.max_alpha.to_radians(),
                            self.num_alpha,
                        ),
                    };

                    // Cache the results for visualization
                    if let Some(results) = self.app.get_simulation_results() {
                        self.simulation_cache = Some(SimulationResultsCache::from_results(results));
                    }

                    self.catch_error(res);
                }

                if ui.button("Save results to file").clicked() {
                    let mut buffer: Vec<u8> = Vec::new();

                    let res = self.app.save_results_to_buffer(&mut buffer);

                    // Initiate file write in async (this is because of the web build)
                    if res.is_ok() {
                        let task = rfd::AsyncFileDialog::new()
                            .set_file_name("results.txt")
                            .save_file();

                        execute(async move {
                            if let Some(file) = task.await {
                                let _ = file.write(&buffer).await;
                            }
                        });
                    }

                    self.catch_error(res);
                }

                ui.separator();

                // Display properties in a table
                if let Some(cache) = &self.simulation_cache {
                    TableBuilder::new(ui)
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .header(24.0, |mut header| {
                            header.col(|ui| {
                                ui.label("α [deg]");
                            });
                            header.col(|ui| {
                                Self::subscript_label(ui, "C", "l");
                            });
                            header.col(|ui| {
                                Self::subscript_label(ui, "C", "m");
                            });
                            header.col(|ui| {
                                Self::subscript_label(ui, "C", "d");
                            });
                        })
                        .body(|body| {
                            body.rows(25.0, cache.rows.len(), |mut row| {
                                let r = &cache.rows[row.index()];
                                row.col(|ui| {
                                    ui.label(&r.alpha);
                                });
                                row.col(|ui| {
                                    ui.label(&r.cl);
                                });
                                row.col(|ui| {
                                    ui.label(&r.cm);
                                });
                                row.col(|ui| {
                                    ui.label(&r.cd);
                                });
                            });
                        });
                }
                // endregion
            });

        // Airfoil plot
        egui::CentralPanel::default().show(ui, |ui| {
            egui_plot::Plot::new("airfoil")
                .data_aspect(1.0) // axis equal
                .x_axis_label("x/c")
                .y_axis_label("y/c")
                .allow_drag(false)
                .show(ui, |ui| {
                    // Point slice
                    if let Some(pts) = self.app.get_airfoil_points() {
                        // PlotPoint slice
                        let plot_pts = Self::points_to_plot_points(pts);

                        // Airfoil polygon
                        let polygon = Polygon::new("Airfoil", plot_pts)
                            .width(0.0)
                            .fill_color(Color32::from_rgb(100, 150, 230));

                        // Draw
                        ui.polygon(polygon);
                    }
                });
        });

        self.error_dialog(ui);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn execute<F: Future<Output = ()> + Send + 'static>(f: F) {
    std::thread::spawn(move || futures::executor::block_on(f));
}

#[cfg(target_arch = "wasm32")]
fn execute<F: Future<Output = ()> + 'static>(f: F) {
    wasm_bindgen_futures::spawn_local(f);
}
