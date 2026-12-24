use super::*;
use std::{cell::Cell, rc::Rc, time::Duration};

#[gpui_kit::test]
fn idle_editor_stops_notifying_and_typing_restarts_blinking(cx: &mut TestAppContext) {
    let h = Harness::new(cx, Document::default());
    let notified = Rc::new(Cell::new(false));
    let _subscription = cx.update(|cx| {
        let notified = notified.clone();
        let text = h.editor.read(cx).current().text.clone();
        cx.observe(&text, move |_, _| {
            notified.set(true);
        })
    });
    let changes_during = |cx: &mut TestAppContext, duration| {
        notified.set(false);
        cx.executor().advance_clock(duration);
        cx.run_until_parked();
        notified.get()
    };

    assert!(changes_during(cx, Duration::from_secs(1)));
    changes_during(cx, Duration::from_secs(9));
    assert!(!changes_during(cx, Duration::from_secs(2)));
    h.type_text(cx, "x");
    assert_eq!(h.value(cx), "x");
    assert!(changes_during(cx, Duration::from_secs(1)));
    changes_during(cx, Duration::from_secs(9));
    assert!(!changes_during(cx, Duration::from_secs(2)));
}

#[gpui_kit::test]
fn theme_changes_preserve_caret_timing(cx: &mut TestAppContext) {
    let h = Harness::new(cx, Document::default());
    h.click(cx, "appearance");
    for id in ["theme-dark", "palette-lagoon", "theme-light"] {
        h.click(cx, id);
        cx.update(|cx| {
            let blink = cx.global::<gpui_kit::base::Theme>().cursor_blink;
            assert_eq!(blink.idle_timeout(), Some(Duration::from_secs(10)));
            assert_eq!(blink.interval(), Some(Duration::from_millis(530)));
        });
    }
}
