use super::*;

const HALF: BlinkPeriod = BlinkPeriod { on: 0.5, off: 0.5 };

fn paint(state: &mut Blink, caret: u64, paint: u64, now: f64) -> (bool, Option<f64>) {
    let wake = step(state, BlinkEvent::Painted { caret, paint, now, key_window: true }, HALF).into_iter().next().map(|BlinkEffect::WakeAt(t)| t);
    (shown(*state, now, HALF), wake)
}

#[test]
fn shows_then_hides_and_wakes_only_at_each_change() {
    let mut b = Blink::default();
    assert_eq!(paint(&mut b, 1, 1, 10.0), (true, Some(10.5)));
    assert_eq!(paint(&mut b, 1, 2, 10.5), (false, Some(11.0)));
    assert_eq!(paint(&mut b, 1, 3, 11.0 - 1e-9), (true, Some(11.5)), "a wake a hair early counts as arrived");
    let (on, wake) = paint(&mut b, 1, 4, 11.2);
    assert!(on && (wake.unwrap() - 11.5).abs() < 1e-9, "a paint between changes keeps the next change");
}

#[test]
fn moving_the_caret_or_missing_a_paint_starts_it_on() {
    let mut b = Blink::default();
    paint(&mut b, 1, 1, 10.0);
    assert!(!paint(&mut b, 1, 2, 10.6).0);
    assert_eq!(paint(&mut b, 2, 3, 10.7), (true, Some(11.2)), "typing shows it and starts the cycle over");
    assert!(!paint(&mut b, 2, 4, 11.3).0);
    assert!(paint(&mut b, 2, 6, 11.4).0, "a paint that drew no caret (blurred, then focused again) starts it on");
}

#[test]
fn an_inactive_window_holds_it_solid_and_wakes_nothing() {
    let mut b = Blink::default();
    let effects = step(&mut b, BlinkEvent::Painted { caret: 1, paint: 1, now: 10.6, key_window: false }, HALF);
    assert!(effects.is_empty() && shown(b, 10.6, HALF));
    assert_eq!(paint(&mut b, 1, 2, 20.0), (true, Some(20.5)), "and starts on when the window is key again");
}

#[test]
fn uneven_periods() {
    let period = BlinkPeriod { on: 0.8, off: 0.2 };
    let mut b = Blink::default();
    let _ = step(&mut b, BlinkEvent::Painted { caret: 1, paint: 1, now: 0.0, key_window: true }, period);
    assert!(shown(b, 0.79, period) && !shown(b, 0.81, period) && shown(b, 1.01, period));
}
