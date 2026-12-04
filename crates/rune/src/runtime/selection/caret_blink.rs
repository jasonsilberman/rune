//! A focused field's caret blinks at the system's rate (AppKit's
//! `NSTextInsertionPointBlinkPeriodOn` and `Off`, half a second each by default). Typing, moving
//! the caret, focusing a field or its window shows it again and starts the cycle over, so it stays
//! solid while the person types and blinks once they pause. Each paint that draws it asks for one
//! wake at its next change, so an idle field draws two frames a second, and those frames change
//! only the caret's rectangle. The caret holds still while its window isn't the key window (or
//! hasn't said it is, as headless runtimes don't).

use rune_core::machine::Effects;

/// How long the caret shows, then hides, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BlinkPeriod {
    pub(crate) on: f64,
    pub(crate) off: f64,
}

impl BlinkPeriod {
    const DEFAULT: BlinkPeriod = BlinkPeriod { on: 0.5, off: 0.5 };

    /// The system's periods, read once.
    pub(crate) fn system() -> BlinkPeriod {
        static PERIOD: std::sync::OnceLock<BlinkPeriod> = std::sync::OnceLock::new();
        *PERIOD.get_or_init(read_system)
    }
}

#[cfg(target_os = "macos")]
fn read_system() -> BlinkPeriod {
    use objc2_core_foundation::{CFNumber, CFPreferencesCopyAppValue, CFString, kCFPreferencesCurrentApplication};
    #[allow(unsafe_code)]
    // SAFETY: A constant CoreFoundation exports, valid for the life of the process.
    let app = unsafe { kCFPreferencesCurrentApplication };
    let millis = |key: &str| {
        let value = CFPreferencesCopyAppValue(&CFString::from_str(key), app)?;
        let ms = match value.downcast::<CFNumber>() {
            Ok(n) => n.as_f64(),
            Err(value) => value.downcast::<CFString>().ok().and_then(|s| s.to_string().trim().parse::<f64>().ok()),
        }?;
        (ms.is_finite() && ms > 0.0).then_some(ms / 1000.0)
    };
    let d = BlinkPeriod::DEFAULT;
    BlinkPeriod {
        on: millis("NSTextInsertionPointBlinkPeriodOn").unwrap_or(d.on),
        off: millis("NSTextInsertionPointBlinkPeriodOff").unwrap_or(d.off),
    }
}

#[cfg(not(target_os = "macos"))]
fn read_system() -> BlinkPeriod {
    BlinkPeriod::DEFAULT
}

/// The caret a paint drew, if it drew one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Blink {
    #[default]
    Gone,
    /// Drawn solid: its window isn't the key window.
    Held { caret: u64, paint: u64 },
    /// Blinking since `since`, starting on.
    Blinking { caret: u64, paint: u64, since: f64 },
}

pub(crate) enum BlinkEvent {
    /// Paint number `paint` draws `caret` (its field and where it sits, hashed) at `now`.
    Painted { caret: u64, paint: u64, now: f64, key_window: bool },
}

#[derive(Debug, PartialEq)]
pub(crate) enum BlinkEffect {
    /// Paint again at this clock time, when the caret turns on or off.
    WakeAt(f64),
}

pub(crate) fn step(state: &mut Blink, event: BlinkEvent, period: BlinkPeriod) -> Effects<BlinkEffect> {
    let BlinkEvent::Painted { caret, paint, now, key_window } = event;
    if !key_window {
        *state = Blink::Held { caret, paint };
        return Effects::none();
    }
    let since = match *state {
        Blink::Blinking { caret: c, paint: p, since } if c == caret && paint <= p + 1 => since,
        _ => now,
    };
    *state = Blink::Blinking { caret, paint, since };
    Effects::one(BlinkEffect::WakeAt(next_change(since, now, period)))
}

/// Whether the caret shows at `now`.
pub(crate) fn shown(state: Blink, now: f64, period: BlinkPeriod) -> bool {
    match state {
        Blink::Gone | Blink::Held { .. } => true,
        Blink::Blinking { since, .. } => into_cycle(since, now, period).1 < period.on,
    }
}

/// How many whole cycles a caret blinking since `since` has run at `now`, and how far into the
/// next it is. A wake lands at its deadline give or take float error, so a hair early counts as
/// arrived.
fn into_cycle(since: f64, now: f64, period: BlinkPeriod) -> (f64, f64) {
    let cycle = period.on + period.off;
    let t = (now - since).max(0.0) + 1e-6;
    let whole = (t / cycle).floor();
    (whole, t - whole * cycle)
}

fn next_change(since: f64, now: f64, period: BlinkPeriod) -> f64 {
    let (whole, at) = into_cycle(since, now, period);
    let end = if at < period.on { period.on } else { period.on + period.off };
    (since + whole * (period.on + period.off) + end).max(now + 1e-3)
}

/// Field `path`'s caret with `edit`: a change of field, caret, text length or composition is a
/// new caret.
pub(crate) fn caret_key(path: &str, edit: &crate::TextEdit) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    (path, edit.carets(), edit.text.len()).hash(&mut h);
    edit.preedit().hash(&mut h);
    h.finish()
}

impl super::RuntimeCore {
    /// Whether the focused field's caret `caret` ([`caret_key`]) shows in this paint. Asks for a
    /// wake at its next change.
    pub(in crate::runtime) fn caret_blinks_on(&mut self, caret: u64) -> bool {
        let key_window = self.host.window_focused == Some(true) && self.frame.live.visible() && self.time_scale > 0.0;
        let period = BlinkPeriod::system();
        let paint = self.paint_count();
        let event = BlinkEvent::Painted { caret, paint, now: self.clock, key_window };
        for effect in step(&mut self.edit.caret_blink, event, period) {
            let BlinkEffect::WakeAt(due) = effect;
            let at = self.t + (due - self.clock) * f64::from(self.time_scale);
            self.motion.arm_loop_wake(due, at);
        }
        shown(self.edit.caret_blink, self.clock, period)
    }
}

#[cfg(test)]
#[path = "caret_blink_tests.rs"]
mod tests;
