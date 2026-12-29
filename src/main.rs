use eframe::egui;

struct App;

impl eframe::App for App {
   fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
       ui.label("test");
   }
}
fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Lumen Map Creation Tool",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App)))
    )
}