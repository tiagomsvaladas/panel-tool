use crate::backend::application::Application;
use crate::backend::structs::airfoil::NormalizedAirfoil;
use crate::backend::structs::vector2::Vector2;
use crate::frontend::plot_cache::PlotCache;
use crate::frontend::simulated_results_cache::SimulationResultsCache;
use egui::text::LayoutJob;
use egui::{Align, Color32, FontId, RichText, TextFormat, TextStyle, Theme};
use egui_extras::{Column, TableBuilder};
use egui_plot::{AxisHints, PlotBounds, PlotImage, PlotPoint, PlotPoints, Polygon};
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

    // Stores the cached results table
    simulation_cache: Option<SimulationResultsCache>,

    // Stores the map texture
    plot_cache: Option<PlotCache>,

    // Constrain plot bounds
    max_plot_bounds: PlotBounds,
    reset_view_flag: bool,

    table_selected_row: Option<usize>,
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
            angle_of_attack: 0.0,

            min_alpha: -5.0,
            max_alpha: 5.0,
            num_alpha: 15,

            selected_sim_mode: SimulationMode::Single,

            simulation_cache: None,
            plot_cache: None,

            max_plot_bounds: PlotBounds::from_min_max([-1.0, -1.0], [1.0, 1.0]),
            reset_view_flag: false,
            table_selected_row: None,
        }
    }
}

/// Helper methods.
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

    /// Resets results and visualization related stuff.
    fn reset_caches(&mut self) {
        self.plot_cache = None;
        self.simulation_cache = None;
        self.table_selected_row = None;
        self.reset_view_flag = true
    }

    /// Computes square bounding box for the plot limits of the airfoil.
    fn compute_max_bounds(points: &[Vector2], scale: f64) -> PlotBounds {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        // Find extrema
        for p in points {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }

        // Center of the bounding box
        let center_x = (min_x + max_x) * 0.5;
        let center_y = (min_y + max_y) * 0.5;

        let half_width = (max_x - min_x).max(max_y - min_y) * 0.5 * scale;

        PlotBounds::from_min_max(
            [center_x - half_width, center_y - half_width],
            [center_x + half_width, center_y + half_width],
        )
    }

    /// Takes the current plot bounds and clamps them to the square bounding box
    fn clamp_bounds(bounds: PlotBounds, max_bounds: PlotBounds) -> PlotBounds {
        let [mut x0, mut y0] = bounds.min();
        let [mut x1, mut y1] = bounds.max();
        let [max_x0, max_y0] = max_bounds.min();
        let [max_x1, max_y1] = max_bounds.max();

        let w = x1 - x0;
        let h = y1 - y0;
        let max_w = max_x1 - max_x0;
        let max_h = max_y1 - max_y0;

        // If zoomed out past max_bounds, snap back
        if w >= max_w || h >= max_h {
            return max_bounds;
        }

        // Shift back inside X limits if panned past an edge
        if x0 < max_x0 {
            x0 = max_x0;
            x1 = max_x0 + w;
        } else if x1 > max_x1 {
            x1 = max_x1;
            x0 = max_x1 - w;
        }

        // Shift back inside Y limits if panned past an edge
        if y0 < max_y0 {
            y0 = max_y0;
            y1 = max_y0 + h;
        } else if y1 > max_y1 {
            y1 = max_y1;
            y0 = max_y1 - h;
        }

        // Return the new clamped bounds
        PlotBounds::from_min_max([x0, y0], [x1, y1])
    }

    /// Call the update events when any airfoil is loaded.
    fn on_airfoil_loaded(&mut self, res: anyhow::Result<()>) {
        if res.is_ok() {
            self.reset_caches();
            if let Some(pts) = self.app.get_airfoil_points() {
                self.max_plot_bounds = Self::compute_max_bounds(pts, 1.5);
            }
        }
        self.catch_error(res);
    }

    /// Generates the pressure map for the selected table row.
    fn update_pressure_map(&mut self, ctx: &egui::Context, idx: usize) {
        let [x0, y0] = self.max_plot_bounds.min();
        let [x1, y1] = self.max_plot_bounds.max();

        match self
            .app
            .create_pressure_coefficient_field(idx, x0..=x1, y0..=y1, 450)
        {
            Ok(field) => self.plot_cache = Some(PlotCache::new(ctx, "pressure", field)),
            Err(err) => self.catch_error(Err(err)),
        }
    }
}

/// Draw methods.
impl EguiApplication {
    /// UI for display the error dialog if an error occurred, and dismiss it.
    fn error_dialog(&mut self, ui: &mut egui::Ui) {
        let Some(msg) = &self.last_error_message else {
            return;
        };
        let mut open = true;
        let mut clicked = false;

        egui::Window::new("Error")
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ui, |ui| {
                ui.label(msg);
                clicked = ui.button("Ok").clicked();
            });

        if !open || clicked {
            self.last_error_message = None;
        }
    }

    /// Helper function to draw a colorbar scale for values.
    fn draw_colorbar(ui: &mut egui::Ui, cache: &PlotCache, height: f32) {
        let bar_width = 16.0;
        let label_width = 48.0;
        let ticks = 5;

        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(bar_width + label_width, height),
            egui::Sense::hover(),
        );

        // Pad top/bottom slightly
        let padding = 10.0;
        let bar_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.top() + padding),
            egui::pos2(rect.left() + bar_width, rect.bottom() - padding),
        );

        let painter = ui.painter();
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

        // Draw the vertical gradient
        painter.image(cache.colorbar.id(), bar_rect, uv, Color32::WHITE);

        // Draw tick marks and values
        let font = TextStyle::Small.resolve(ui.style());
        let text_color = ui.visuals().text_color();
        let tick_stroke = egui::Stroke::new(1.0, text_color);

        for i in 0..ticks {
            // 0.0 (top) -> 1.0 (bottom)
            let frac = i as f32 / (ticks - 1) as f32;

            // Linearly interpolate the y position from top to bottom
            let y = egui::lerp(bar_rect.top()..=bar_rect.bottom(), frac);

            // Calculate associated value through linear interpolation
            let value = cache.z_max - (cache.z_max - cache.z_min) * frac as f64;

            // Draw tick
            painter.line_segment(
                [
                    egui::pos2(bar_rect.right(), y),
                    egui::pos2(bar_rect.right() + 4.0, y),
                ],
                tick_stroke,
            );
            // Draw text
            painter.text(
                egui::pos2(bar_rect.right() + 7.0, y),
                egui::Align2::LEFT_CENTER,
                format!("{value:.2}"),
                font.clone(),
                text_color,
            );
        }
    }

    fn draw_property_viewer(&mut self, ui: &mut egui::Ui) {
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
                        self.reset_caches();
                    }

                    // Generate button (application call)
                    if cols[2].button("Generate").clicked() {
                        let res = self
                            .app
                            .airfoil_from_naca_code(self.naca_code, self.num_points);
                        self.on_airfoil_loaded(res);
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
                        self.plot_cache = None;
                        self.table_selected_row = None;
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
                let mut clicked_row = None;

                if let Some(cache) = &self.simulation_cache {
                    ui.add(egui::Label::new(
                        RichText::new("Select a row for pressure coefficient visualization.").text_style(TextStyle::Small)
                    ));


                    TableBuilder::new(ui)
                        .sense(egui::Sense::click())
                        .striped(true)
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .column(Column::remainder())
                        .header(24.0, |mut header| {
                            header.col(|ui| {
                                ui.label("α [deg]");
                            });
                            header.col(|ui| {
                                Self::subscript_label(ui, "C", "L");
                            });
                            header.col(|ui| {
                                Self::subscript_label(ui, "C", "M");
                            });
                            header.col(|ui| {
                                Self::subscript_label(ui, "C", "D");
                            });
                        })
                        .body(|body| {
                            body.rows(25.0, cache.rows.len(), |mut row| {
                                let idx = row.index();
                                // Mark selected
                                row.set_selected(self.table_selected_row == Some(idx));

                                let r = &cache.rows[idx];

                                let mut add_col = |txt: &String| {
                                    row.col(|ui| {
                                        ui.add(egui::Label::new(txt).selectable(false));
                                    })
                                };

                                add_col(&r.alpha);
                                add_col(&r.cl);
                                add_col(&r.cm);
                                add_col(&r.cd);

                                // Detect selection
                                if row.response().clicked() {
                                    self.table_selected_row = Some(idx);

                                    clicked_row = Some(idx);
                                }
                            });
                        });
                }

                // Create the heat map
                if let Some(idx) = clicked_row {
                    self.table_selected_row = Some(idx);
                    self.update_pressure_map(ui.ctx(), idx);
                }
                // endregion
            });
    }

    fn draw_plot(&mut self, ui: &mut egui::Ui) {
        // Airfoil plot
        egui::CentralPanel::default().show(ui, |ui| {
            // The plot should always fit the app, and be square and vertically centered
            // Reserve space for the color bar if needed

            let has_map = self.plot_cache.is_some();
            let colorbar_space = if has_map { 80.0 } else { 0.0 };

            let side = (ui.available_width() - colorbar_space)
                .min(ui.available_height())
                .max(50.0);

            let pad_x = ((ui.available_width() - (side + colorbar_space)) * 0.5).max(0.0);
            let pad_y = ((ui.available_height() - side) * 0.5).max(0.0);

            ui.add_space(pad_y);
            ui.horizontal(|ui| {
                ui.add_space(pad_x);
                let background_color = ui.visuals().extreme_bg_color;

                egui_plot::Plot::new("airfoil")
                    .width(side)
                    .height(side)
                    .data_aspect(1.0) // axis equal
                    .allow_double_click_reset(false)
                    .custom_x_axes(vec![
                        AxisHints::new_x().label("x/c").label_spacing(30.0..=50.0),
                    ])
                    .y_axis_label("y/c")
                    .set_margin_fraction(egui::Vec2::ZERO)
                    .show(ui, |ui| {
                        // View reset code
                        if self.reset_view_flag || ui.response().double_clicked() {
                            ui.set_plot_bounds(self.max_plot_bounds);
                            self.reset_view_flag = false;
                        } else {
                            let clamped =
                                Self::clamp_bounds(ui.plot_bounds(), self.max_plot_bounds);
                            ui.set_plot_bounds(clamped);
                        }

                        // Draw the pressure coefficient map
                        if let Some(cache) = &self.plot_cache {
                            let image =
                                PlotImage::new("", cache.texture.id(), cache.center, cache.size);
                            ui.image(image);
                        }

                        // Draw the airfoil polygon
                        if let Some(pts) = self.app.get_airfoil_points() {
                            let plot_pts = Self::points_to_plot_points(pts);

                            let color = if has_map {
                                background_color
                            } else if ui.ctx().theme() == Theme::Dark {
                                Color32::from_rgb(56, 62, 72)
                            } else {
                                Color32::from_rgb(220, 224, 230)
                            };

                            let polygon = Polygon::new("", plot_pts)
                                .stroke(egui::Stroke::new(1.5, Color32::from_rgb(128, 128, 128)))
                                .fill_color(color);

                            ui.polygon(polygon);
                        }
                    });

                if let Some(cache) = &self.plot_cache {
                    ui.add_space(8.0);
                    Self::draw_colorbar(ui, cache, side.max(20.0));
                }
            });
        });
    }
}

impl eframe::App for EguiApplication {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Check if user opened a file for an airfoil
        if let Ok(bytes) = self.airfoil_file_rx.try_recv() {
            let res = self.app.airfoil_from_file(bytes.as_slice());
            self.on_airfoil_loaded(res);
        }

        self.draw_property_viewer(ui);

        self.draw_plot(ui);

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
