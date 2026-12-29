use eframe::egui;

struct App{
    tiles: Vec<Vec<u8>>
}

impl eframe::App for App {
   fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
       let rect = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(100.0, 100.0));
       let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
       ui.painter().rect_filled(rect, 0.0, egui::Color32::DARK_GRAY);
       if response.clicked() {
           let p = response.interact_pointer_pos().unwrap();
       }
       if response.dragged() {
           if let Some(p) = response.hover_pos() {
               // TODO
           }
       }
   }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Lumen Map Creation Tool",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App {
            tiles: vec![],
        })))
    )
}