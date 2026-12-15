//! `number_input` (Kit): tippen, begrenzen, −/+ per Name, Pfeiltasten, Screenreader-Rolle.
#![cfg(all(feature = "testing", feature = "kit"))]

use velt::prelude::*;
use velt::testing::TestApp;

fn app_with(every: Signal<f64>, seen: Signal<Vec<String>>) -> TestApp {
    TestApp::new(move |_| {
        col()
            .p(16.0)
            .gap(8.0)
            .child(
                number_input(every, 5.0, 120.0, 5.0)
                    .test_id("every")
                    .on_change(move |v| seen.update(|s| s.push(v.to_string()))),
            )
            .child(button("Other").test_id("other"))
    })
}

#[test]
fn number_input_is_a_spinbutton_with_named_buttons() {
    let every = Signal::new(10.0);
    let mut app = app_with(every, Signal::new(Vec::new()));
    let field = app.find("role:spinbutton");
    assert_eq!(field.range, Some((10.0, 5.0, 120.0)));
    assert_eq!(field.value.as_deref(), Some("10"));
    assert!(field.focusable);
    assert_eq!(app.find("role:button:Increase").role, "button");
    app.click("Increase");
    assert_eq!(every.get(), 15.0);
    app.click("Decrease").click("Decrease");
    assert_eq!(every.get(), 5.0);
    app.assert_text("role:spinbutton", "5");
    assert!(app.find("Decrease").disabled, "at the minimum");
    app.assert_no_errors();
}

#[test]
fn typing_sets_the_value_and_enter_or_leaving_clamps() {
    let every = Signal::new(10.0);
    let seen = Signal::new(Vec::new());
    let mut app = app_with(every, seen);
    // The test id sits on the whole control; `fill` finds the text field inside.
    app.fill("#every", "30");
    assert_eq!(every.get(), 30.0, "a valid number in range counts while typing");
    // Out of range: the value stays while typing, Enter clamps it.
    app.fill("role:spinbutton", "-3");
    assert_eq!(every.get(), 30.0);
    app.press("Enter");
    assert_eq!(every.get(), 5.0);
    app.assert_text("role:spinbutton", "5");
    app.fill("role:spinbutton", "500").press("Enter");
    assert_eq!(every.get(), 120.0);
    app.assert_text("role:spinbutton", "120");
    // Not a number, then leave the field: back to the last value.
    app.fill("role:spinbutton", "abc");
    app.click("#other");
    assert_eq!(every.get(), 120.0);
    app.assert_text("role:spinbutton", "120");
    // Arrow keys step inside the field.
    app.focus("role:spinbutton").press("Down").press("Down");
    assert_eq!(every.get(), 110.0);
    app.press("PageDown");
    assert_eq!(every.get(), 60.0);
    // A change from the app shows up in the field.
    every.set(45.0);
    app.settle();
    app.assert_text("role:spinbutton", "45");
    // "50" is the valid prefix of "500" while typing.
    assert_eq!(seen.get(), ["30", "5", "50", "120", "115", "110", "60"]);
    app.assert_no_errors();
}

#[test]
fn labeled_number_input_has_an_accessible_name() {
    let guests = Signal::new(2.0);
    let mut app = TestApp::new(move |_| {
        col().child(number_input_labeled(guests, 1.0, 12.0, 1.0, "Guests")).child(stepper_labeled(
            Signal::new(1.5),
            0.0,
            5.0,
            0.5,
            "Quantity",
        ))
    });
    let field = app.find("role:spinbutton:Guests");
    assert_eq!(field.value.as_deref(), Some("2"));
    assert_eq!(app.find("role:spinbutton:Quantity").value.as_deref(), Some("1.5"));
    app.assert_no_errors();
}
