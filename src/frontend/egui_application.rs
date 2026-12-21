use crate::backend::application::Application;

#[derive(Default)]
pub struct EguiApplication {
    app : Application,

    last_error_message: Option<String>,

    naca_code : u16,
    num_points : usize,
}

impl EguiApplication {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    pub fn catch_error(&mut self, result : anyhow::Result<()>) {
        if let Err(err) = result {
            self.last_error_message = Some(format!("{}", err));
        }
    }
}

impl eframe::App for EguiApplication {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.columns(2, |cols| {
                cols[1].heading("Airfoil parameters");

                cols[1].add(
                egui::DragValue::new(&mut self.naca_code)
                    .range(0..=9999)
                    .prefix("NACA code: ")
                );

                cols[1].add(
                egui::DragValue::new(&mut self.num_points)
                    .range(2..=1000)
                    .prefix("Number of points: ")
                );

                if cols[1].button("Generate airfoil").clicked() {
                    let res = self.app.airfoil_from_naca_code(self.naca_code.into(), self.num_points.into());

                    self.catch_error(res);
                }


                cols[1].separator();

            });

            // Error dialog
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
                if !open { self.last_error_message = None; }
            }
        });
    }
}