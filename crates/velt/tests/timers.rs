//! `set_timeout`/`set_interval` mit `TimerHandle`: abbrechen, auch aus dem eigenen Lauf heraus,
//! in virtueller Zeit (`wait_ms`).
#![cfg(feature = "testing")]

use std::time::Duration;

use velt::prelude::*;
use velt::testing::TestApp;

#[test]
fn interval_runs_until_cancelled() {
    let ticks = Signal::new(0);
    let running = Signal::new(None::<TimerHandle>);
    let mut app = TestApp::new(move |_| {
        col()
            .child(text(format!("Ticks: {}", ticks.get())).test_id("ticks"))
            .child(button("Start").on_click(move |_| {
                running.set(Some(set_interval(Duration::from_secs(1), move || ticks.update(|n| *n += 1))));
            }))
            .child(button("Stop").on_click(move |_| {
                if let Some(h) = running.get() {
                    h.cancel();
                }
            }))
    });
    app.click("Start");
    app.wait_ms(3_500);
    app.assert_text("#ticks", "Ticks: 3");
    assert!(running.get().is_some_and(|h| h.is_pending()));
    app.click("Stop");
    app.wait_ms(5_000);
    app.assert_text("#ticks", "Ticks: 3");
    assert!(!running.get().unwrap().is_pending());
}

#[test]
fn interval_can_cancel_itself() {
    let n = Signal::new(0);
    let me = Signal::new(None::<TimerHandle>);
    let mut app = TestApp::new(move |_| text(format!("{}", n.get())));
    me.set(Some(set_interval(Duration::from_millis(100), move || {
        n.update(|x| *x += 1);
        if n.get() == 3
            && let Some(h) = me.get()
        {
            h.cancel();
        }
    })));
    app.wait_ms(1_000);
    assert_eq!(n.get(), 3);
}

#[test]
fn timeout_cancel_and_drop() {
    let fired = Signal::new(0);
    let mut app = TestApp::new(move |_| text(format!("{}", fired.get())));
    let h = set_timeout(Duration::from_secs(2), move || fired.update(|n| *n += 1));
    assert!(h.is_pending());
    h.cancel();
    assert!(!h.is_pending());
    app.wait_ms(3_000);
    assert_eq!(fired.get(), 0, "cancelled");
    // Dropping the handle does not cancel the timer.
    let _ = set_timeout(Duration::from_secs(1), move || fired.update(|n| *n += 1));
    app.wait_ms(1_500);
    assert_eq!(fired.get(), 1);
    // A fired timeout is no longer pending; cancelling it does nothing.
    let h = set_timeout(Duration::from_millis(10), move || fired.update(|n| *n += 1));
    app.wait_ms(100);
    assert!(!h.is_pending());
    h.cancel();
    assert_eq!(fired.get(), 2);
}

#[test]
fn clock_now_follows_virtual_time() {
    let mut app = TestApp::new(|_| text("clock"));
    let start = velt::core::clock::now();
    app.wait_ms(10_000);
    let passed = velt::core::clock::now() - start;
    assert!(passed >= Duration::from_secs(10) && passed < Duration::from_secs(11), "{passed:?}");
}
