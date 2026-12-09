//! Comparison app: sidebar (50 items), header with counter, text input, button, 24 cards.
use velt::prelude::*;

fn main() {
    let count = Signal::new(0i32);
    let query = Signal::new(String::new());

    App::new(move |_cx| {
        let sidebar = scroll().w(220.0).h_full().child(
            col()
                .w_full()
                .p(8.0)
                .gap(2.0)
                .children((1..=50).map(|i| body(format!("Item {i}")).px(10.0).py(6.0))),
        );

        let header = row()
            .w_full()
            .h(52.0)
            .px(16.0)
            .child(heading("Compare App"))
            .child(spacer())
            .child(body(format!("Count: {}", count)));

        let toolbar = row()
            .w_full()
            .gap(8.0)
            .child(input(query, "Type here...").grow(1.0))
            .child(button_primary("Increment").on_click(count.inc()));

        let cards = grid(4).w_full().gap(12.0).children((1..=24).map(|i| {
            card()
                .p(14.0)
                .gap(6.0)
                .child(subheading(format!("Card {i}")))
                .child(muted("First line of card text."))
                .child(muted("Second line of card text."))
        }));

        row().w_full().h_full().bg(theme().background).child(sidebar).child(
            col().grow(1.0).h_full().child(header).child(
                scroll().w_full().grow(1.0).child(col().w_full().p(16.0).gap(12.0).child(toolbar).child(cards)),
            ),
        )
    })
    .title("Compare")
    .size(960.0, 640.0)
    .run();
}
