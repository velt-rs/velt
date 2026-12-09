use eframe::egui;

#[derive(Default)]
struct App {
    count: i32,
    text: String,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("sidebar").exact_size(220.0).resizable(false).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for i in 1..=50 {
                    ui.label(format!("Item {i}"));
                }
            });
        });
        egui::Panel::top("header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Compare App");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("Count: {}", self.count));
                });
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.text).hint_text("Type here..."));
                    if ui.button("Increment").clicked() {
                        self.count += 1;
                    }
                });
                ui.add_space(12.0);
                egui::Grid::new("cards").num_columns(4).spacing([12.0, 12.0]).show(ui, |ui| {
                    for i in 1..=24 {
                        ui.group(|ui| {
                            ui.set_width(140.0);
                            ui.vertical(|ui| {
                                ui.strong(format!("Card {i}"));
                                ui.label("First line of card text.");
                                ui.label("Second line of card text.");
                            });
                        });
                        if i % 4 == 0 {
                            ui.end_row();
                        }
                    }
                });
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]).with_title("Compare"),
        ..Default::default()
    };
    eframe::run_native("Compare", options, Box::new(|_cc| Ok(Box::new(App::default()))))
}
