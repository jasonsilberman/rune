//! Labels measured in the app's fonts.

use std::ops::Range;
use std::rc::Rc;

use rune::{Color, Span, TextStyle};
use rune_diagram::{Code, Lines, Text, mono_size};

pub(crate) struct Fonts;

/// Rune's text, as [`rune_diagram`] measures labels with it.
pub(crate) fn fonts() -> Rc<dyn Text> {
    Rc::new(Fonts)
}

impl Text for Fonts {
    fn size(&self, text: &str, code: &Code, font: TextStyle, max: Option<f32>) -> [f32; 2] {
        rune::text::measure(text, &spans(code, font, None), font, max).into()
    }
}

impl Lines for Fonts {
    fn lines(&self, text: &str, font: TextStyle, max: Option<f32>) -> Vec<(Range<usize>, f32)> {
        rune::text::measure_lines(text, font, max)
    }
}

/// The spans that set the code in `font`'s size, monospaced; code inside prose sits on a `pill`
/// when one is given, as inline code does in Markdown.
pub(crate) fn spans(code: &Code, font: TextStyle, pill: Option<Color>) -> Vec<Span> {
    let size = mono_size(font);
    code.ranges
        .iter()
        .map(|r| {
            let mut s = Span::new(r.start, r.end).mono().size(size);
            if let Some(bg) = pill.filter(|_| !code.whole) {
                s.bg = Some(bg);
                s.bg_pad = 2.5;
            }
            s
        })
        .collect()
}
