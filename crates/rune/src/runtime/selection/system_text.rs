//! `App::system_text_colors`: every text field's caret and every text selection in the
//! platform's colours, as a native field draws them, whatever colours the views ask for. On
//! macOS the caret is `textInsertionPointColor` (the accent unless the person picked another),
//! the highlight `selectedTextBackgroundColor` while the window is active and
//! `unemphasizedSelectedTextBackgroundColor` while it isn't, with square corners. A caret a view
//! hides (fully transparent, as a read-only field's) stays hidden.

use crate::{Color, SelectionStyle};

impl super::RuntimeCore {
    /// The colour a field's caret draws in, given the one its view asks for.
    pub(in crate::runtime) fn field_caret_color(&self, own: Color) -> Color {
        if self.edit.system_colors && own.a > 0.0 { self.host.system_accent.caret(self.env.system_dark) } else { own }
    }

    /// The highlight and selected ink of a selection whose view asks for `style` (else `plain`),
    /// in a window that is `active` or not.
    pub(in crate::runtime) fn selection_colors(&self, style: Option<SelectionStyle>, plain: Color, active: bool) -> (Color, Option<Color>) {
        let style = if self.edit.system_colors { Some(self.host.system_accent.selection(self.env.system_dark)) } else { style };
        style.map_or((plain, None), |st| st.pick(active))
    }

    /// The corner radius of a field's selection highlight, in points at scale `s`.
    pub(in crate::runtime) fn selection_radius(&self, s: f32) -> f32 {
        if self.edit.system_colors { 0.0 } else { 2.0 * s }
    }
}
