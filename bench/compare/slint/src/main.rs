slint::include_modules!();

fn main() {
    let ui = AppWindow::new().unwrap();
    let weak = ui.as_weak();
    ui.on_increment(move || {
        let ui = weak.unwrap();
        ui.set_count(ui.get_count() + 1);
    });
    ui.run().unwrap();
}
