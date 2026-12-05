use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([320.0, 240.0]),
            ..Default::default()
    };

    eframe::run_native(
        "Audiver", 
        options, 
        Box::new(|cc| {
            // provides image support
            egui_extras::install_image_loaders(&cc.egui_ctx);

            // Box holds the MyApp concrete class.
            Ok(Box::<MyApp>::default())
        }),
    )
}

struct MyApp {
    name: String,
}

// 
impl Default for MyApp {
    fn default() -> Self {
        Self {
            name: "Nebora".to_owned()
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(self.name.clone());
        });
    }
}