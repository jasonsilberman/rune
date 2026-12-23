//! Measuring labels in the renderer's own fonts.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use crate::{Code, TextStyle};

/// Where a label's lines sit in its box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// The renderer's text: labels are measured with it as they will be drawn.
pub trait Text {
    /// The size `text` takes in `font`, its `code` monospaced ([`crate::mono_size`]), wrapped to
    /// `max` points when one is given.
    fn size(&self, text: &str, code: &Code, font: TextStyle, max: Option<f32>) -> [f32; 2];

    /// Each line's byte range in `text` and its baseline from the top of the box.
    fn lines(&self, text: &str, font: TextStyle, max: Option<f32>) -> Vec<(Range<usize>, f32)>;
}

thread_local! {
    static TEXT: RefCell<Option<Rc<dyn Text>>> = const { RefCell::new(None) };
}

/// Runs `f`, a layout or a drawing, measuring with `text`.
pub(crate) fn measuring<R>(text: Rc<dyn Text>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Rc<dyn Text>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEXT.set(self.0.take());
        }
    }
    let _restore = Restore(TEXT.replace(Some(text)));
    f()
}

fn text() -> Rc<dyn Text> {
    let set = TEXT.with_borrow(Clone::clone);
    #[cfg(test)]
    let set = set.or_else(|| Some(crate::tests::fonts()));
    set.expect("labels are measured inside `measuring`")
}

pub(crate) fn size(s: &str, code: &Code, font: TextStyle, max: Option<f32>) -> [f32; 2] {
    text().size(s, code, font, max)
}

pub(crate) fn lines(s: &str, font: TextStyle, max: Option<f32>) -> Vec<(Range<usize>, f32)> {
    text().lines(s, font, max)
}
