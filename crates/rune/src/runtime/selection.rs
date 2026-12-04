//! Text selection, links, text marks, field click/caret handling and select-all.
use super::*;

pub(super) mod caret;
pub(crate) mod caret_at;
pub(super) mod caret_blink;
pub(super) mod click;
pub(super) mod field_lines;
pub(crate) mod image_menu;
mod link_decos;
pub(crate) mod link_menu;
pub(super) mod links;
pub(crate) mod positioned;
pub(super) mod select_all;
pub(crate) mod selectable;
mod system_text;
pub(super) mod text_marks;
pub(crate) mod touch_ui;
pub(super) mod visibility;

#[cfg(test)]
mod selection_extend_tests;
