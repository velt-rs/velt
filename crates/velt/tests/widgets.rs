//! Widget-API im Zusammenspiel: `.on_change(..)` an Auswahl-Widgets, beide Signaltypen an
//! `select`/`combobox`, Toasts ohne `toaster()`, `Dialog`- und `Sheet`-Builder.
#![cfg(all(feature = "testing", feature = "kit"))]

use velt::prelude::*;
use velt::testing::TestApp;

fn last(seen: Signal<Vec<String>>) -> String {
    seen.with(|s| s.last().cloned().unwrap_or_default())
}

/// `.on_change(..)`: Wert als Text, nur bei echter Änderung, auch per Tastatur und über einen
/// Wrapper.
#[test]
fn on_change_an_auswahl_widgets() {
    let wifi = Signal::new(false);
    let agree = Signal::new(false);
    let size = Signal::new(0usize);
    let tab = Signal::new(0usize);
    let volume = Signal::new(0.5f32);
    let plan = Signal::new(0usize);
    let align = Signal::new(0usize);
    let fruit = Signal::new(None::<usize>);
    let price = Signal::new(50.0f32);
    let notify = Signal::new(false);
    let seen = Signal::new(Vec::<String>::new());
    let note = move |name: &'static str| move |v: &str| seen.update(|s| s.push(format!("{name}={v}")));
    let mut app = TestApp::new(move |_| {
        col()
            .p(16.0)
            .gap(10.0)
            .child(switch(wifi).test_id("wifi").on_change(note("wifi")))
            .child(checkbox(agree, "Agree to terms").on_change(note("agree")))
            .child(select(&["Small", "Medium", "Large"], size).test_id("size").on_change(note("size")))
            .child(tabs(&["Account", "Password"], tab).on_change(note("tab")))
            .child(slider(volume).test_id("volume").on_change(note("volume")))
            .child(radio_group(&["Free plan", "Pro plan"], plan).on_change(note("plan")))
            .child(toggle_group(&["Align left", "Align right"], align).on_change(note("align")))
            .child(combobox(&["Apple", "Pear"], fruit, "Pick a fruit").test_id("fruit").on_change(note("fruit")))
            .child(slider_with(price, 0.0, 100.0, 5.0).test_id("price").on_change(note("price")))
            // Wrapper: `.on_change` geht an den Schalter darin.
            .child(row().gap(8.0).child(text("Notifications")).child(switch(notify)).on_change(note("notify")))
    })
    .size(600.0, 900.0);

    app.click("#wifi");
    assert_eq!(last(seen), "wifi=true");
    assert!(wifi.get());
    app.click("Agree to terms");
    assert_eq!(last(seen), "agree=true");

    app.click("#size").click("Medium");
    assert_eq!(last(seen), "size=Medium");
    assert_eq!(size.get(), 1);

    app.click("Password");
    assert_eq!(last(seen), "tab=Password");
    let n = seen.with(|s| s.len());
    app.click("Password");
    assert_eq!(seen.with(|s| s.len()), n, "gleiche Option: kein on_change");

    let b = app.find("#volume").bounds;
    app.drag("#volume", &format!("{},{}", b.x + b.w + 20.0, b.y + b.h / 2.0));
    assert_eq!(last(seen), "volume=1");

    app.click("Pro plan");
    assert_eq!(last(seen), "plan=Pro plan");
    app.press("Up");
    assert_eq!(last(seen), "plan=Free plan", "Pfeiltasten melden auch");
    assert_eq!(plan.get(), 0);

    app.click("Align right");
    assert_eq!(last(seen), "align=Align right");

    app.click("Pick a fruit").click("Pear");
    assert_eq!(last(seen), "fruit=Pear");
    // Wieder öffnen: der Auslöser zeigt jetzt „Pear“, die Option in der Liste liegt darüber.
    app.click("Pear");
    let item = app.find_all("role:button:Pear").pop().unwrap().center();
    app.click(&format!("{},{}", item.x, item.y));
    assert_eq!(last(seen), "fruit=", "Aufheben meldet leeren Text");
    assert_eq!(fruit.get(), None);

    let p = app.find("#price").bounds;
    app.drag("#price", &format!("{},{}", p.x + p.w + 20.0, p.y + p.h / 2.0));
    assert_eq!(last(seen), "price=100");
    app.press("Left");
    assert_eq!(last(seen), "price=95");

    let switches = app.find_all("role:switch");
    let c = switches[1].center();
    app.click(&format!("{},{}", c.x, c.y));
    assert_eq!(last(seen), "notify=true");
    app.assert_no_errors();
}

/// Toasts erscheinen von selbst (kein `toaster()` in der View) und nicht doppelt, wenn alter Code
/// `toaster()` noch einhängt.
#[test]
fn toasts_ohne_toaster() {
    let mut app =
        TestApp::new(|_| col().p(16.0).child(button_primary("Save").on_click(|_| toast_success("Saved to disk"))));
    app.click("Save");
    app.assert_visible("Saved to disk");

    #[allow(deprecated)]
    let mut old = TestApp::new(|_| {
        stack().full().child(button_primary("Save").on_click(|_| toast("Saved again"))).child(toaster())
    });
    old.click("Save");
    assert_eq!(old.find_all("Saved again").len(), 1, "genau ein Stapel");
    app.assert_no_errors();
}

/// `Dialog` und `Sheet` als Builder: weggelassene Teile fehlen, Fußzeile rechts, Esc schließt.
#[test]
fn dialog_und_sheet_builder() {
    let dialog_open = Signal::new(true);
    let sheet_open = Signal::new(false);
    let mut app = TestApp::new(move |_| {
        col()
            .p(16.0)
            .child(button("Open sheet").on_click(move |_| sheet_open.set(true)))
            .child(
                Dialog::new(dialog_open)
                    .title("Delete project?")
                    .footer(button("Cancel").on_click(move |_| dialog_open.set(false)))
                    .footer(button_destructive("Delete")),
            )
            .child(Sheet::new(sheet_open).side(SheetSide::Left).width(300.0).title("Filters").child(text("Only open")))
    })
    .size(900.0, 600.0);
    let cancel = app.find("Cancel").bounds;
    let delete = app.find("Delete").bounds;
    assert!(delete.x > cancel.x, "Fußzeile nebeneinander");
    let dialog = app.find("role:dialog").bounds;
    assert!((dialog.x + dialog.w - (delete.x + delete.w)) < 30.0, "rechtsbündig: {dialog:?} / {delete:?}");
    app.press("Escape");
    app.assert_gone("Delete project?");

    app.click("Open sheet");
    app.assert_visible("Only open");
    let filters = app.find("Filters").bounds;
    assert!(filters.x < 100.0, "Sheet dockt links an: {filters:?}");
    app.press("Escape").wait_ms(400);
    app.assert_gone("Only open");
    app.assert_no_errors();
}

/// `select` und `combobox` nehmen beide `Signal<usize>` (immer eine Option gewählt) und
/// `Signal<Option<usize>>` (startet leer mit Platzhalter); `Signal::new(None)` und
/// `Signal::new(1)` brauchen keine Typangabe.
#[test]
fn select_und_combobox_mit_beiden_signaltypen() {
    let size = Signal::new(None);
    let fruit = Signal::new(1);
    let seen = Signal::new(Vec::<String>::new());
    let note = move |name: &'static str| move |v: &str| seen.update(|s| s.push(format!("{name}={v}")));
    let mut app = TestApp::new(move |_| {
        col()
            .p(16.0)
            .gap(10.0)
            .child(select(&["Small", "Medium", "Large"], size).on_change(note("size")))
            .child(combobox(&["Apple", "Pear"], fruit, "Pick a fruit").on_change(note("fruit")))
    })
    .size(600.0, 600.0);

    app.assert_visible("Select …");
    app.click("Select …").click("Large");
    assert_eq!(size.get(), Some(2));
    assert_eq!(last(seen), "size=Large");
    app.assert_gone("Select …");

    // Signal<usize>: zeigt gleich „Pear“, erneutes Wählen hebt nichts auf.
    app.assert_gone("Pick a fruit");
    app.click("Pear");
    let n = seen.with(|s| s.len());
    let item = app.find_all("role:button:Pear").pop().unwrap().center();
    app.click(&format!("{},{}", item.x, item.y));
    assert_eq!(fruit.get(), 1, "bleibt gewählt");
    assert_eq!(seen.with(|s| s.len()), n, "keine Änderung, kein on_change");
    app.assert_gone("Apple");
    app.click("Pear").click("Apple");
    assert_eq!(fruit.get(), 0);
    assert_eq!(last(seen), "fruit=Apple");
    app.assert_no_errors();
}
