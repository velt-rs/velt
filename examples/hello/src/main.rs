//! Das kleinste sinnvolle Velt-Programm: Zähler + Live-Dialog im shadcn/ui-Stil.
//! `cargo run --release -p hello`
//! Oder live im `velt dev --bin hello`: Dialog öffnen, etwas eintippen und im Code `.gap(8.0)`
//! ändern – Abstand & Labels springen live um, ohne Neustart und ohne Eingabeverlust.

use velt::prelude::*;

pub fn main() {
    let count = Signal::new(0i32);
    let dialog_open = Signal::new(std::env::args().any(|a| a == "--open-dialog"));
    let name = Signal::new(String::new());
    let email = Signal::new(String::new());

    App::new(move |_cx| {
        vstack![
            titlebar_spacer(),
            col().tw("w-full flex-1 items-center justify-center p-6").child(
                card_box![
                    card_header("Velt Counter", "Reines Rust, shadcn/ui + Zero-Compile Live-Patch."),
                    col()
                        .tw("items-center py-4 gap-2")
                        .child(text(count).font_size(64.0).bold().tabular().tracking(-0.04).test_id("count"))
                        .child(badge_secondary("0 % CPU im Leerlauf")),
                    separator(),
                    hstack![
                        button_outline("Zurücksetzen").on_click(count.set_to(0)),
                        spacer(),
                        button_ghost("Dialog testen").on_click(dialog_open.set_to(true)),
                        button_secondary("−1").on_click(count.dec()),
                        button_primary("+1").on_click(count.inc()),
                    ]
                    .w_full()
                    .gap(8.0)
                    .pt(2.0),
                ]
                .w(420.0),
            ),
            Dialog::new(dialog_open)
                .title("Live-Patch Testdialog")
                .description("Ändere Abstände oder Button-Texte im Code – Dialog, Fokus & Eingaben bleiben erhalten.")
                .child(
                    vstack![
                        field_label("Name"),
                        input(name, "z. B. Ada Lovelace"),
                        field_label("E-Mail"),
                        input(email, "ada@velt.rs"),
                    ]
                    .gap(8.0)
                )
                .footer(
                    hstack![
                        button_outline("Abbrechen").on_click(dialog_open.set_to(false)),
                        button_primary("Speichern").on_click(dialog_open.set_to(false)),
                    ]
                    .w_full()
                    .justify_end()
                    .gap(8.0)
                ),
        ]
        .tw("w-full h-full bg-background")
    })
    .title("Hallo Velt")
    .size(620.0, 480.0)
    .run();
}
