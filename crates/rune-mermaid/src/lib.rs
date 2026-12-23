//! Native ```` ```mermaid ```` diagrams for Rune: [`rune_diagram`] parses and lays each one out,
//! and this crate draws it with [`rune::Shape`]s and text, so it themes with the app and stays
//! crisp at any scale. No JavaScript, web view or network. [`rune_diagram`] lists the diagram
//! types and the syntax each reads.
//!
//! **Streaming.** Each node, edge, participant, message and frame is its own element, keyed by
//! what it is (a flowchart node by its id), so a diagram rebuilt as its source grows keeps what
//! it has drawn. [`render_streaming`] brings each new one in on its own: nodes fade and grow in,
//! edges and messages draw on from source to target with the arrowhead landing last, frames
//! fade; anything already there glides to its new place. While it streams the diagram only grows:
//! each build holds to the last one's ranks, order and places, so nothing doubles back and no gap
//! closes. [`render_streamed`] lays the finished source out as [`render`] and
//! [`render_with_hover`] do (they draw everything the frame it mounts), so a diagram settles in
//! one glide once it has all arrived and doesn't move after.

#![forbid(unsafe_code)]

mod drawing;
mod element;
mod measure;
mod scenes;

use rune::{Color, El};

pub use drawing::{DrawingModel, prepare_drawing, try_prepare_drawing};
use measure::fonts;
pub use rune_diagram::{DiagramStyle, Hover, MermaidError, Scene, may_draw, supported, supported_with};

/// `src` drawn as a diagram card in `style`, or `None` when it is outside the supported subset.
pub fn render(src: &str, style: &DiagramStyle) -> Option<El> {
    try_render(src, style).ok()
}

/// Like [`render`], returning a [`MermaidError`] explaining why `src` produced no diagram.
pub fn try_render(src: &str, style: &DiagramStyle) -> Result<El, MermaidError> {
    try_render_with_hover(src, style, Hover::Edges, style.text.alpha(0.9))
}

/// [`render`], with `hover` lighting up in `color` while the pointer is over a flowchart, state
/// or class diagram node; an edge, or its label, lights itself and its label whatever `hover` is
/// short of [`Hover::Off`].
pub fn render_with_hover(src: &str, style: &DiagramStyle, hover: Hover, color: Color) -> Option<El> {
    try_render_with_hover(src, style, hover, color).ok()
}

/// Like [`render_with_hover`], returning a [`MermaidError`] explaining why `src` produced no
/// diagram.
pub fn try_render_with_hover(src: &str, style: &DiagramStyle, hover: Hover, color: Color) -> Result<El, MermaidError> {
    render_inner(src, style, hover, color, Mode::Still)
}

/// [`render_with_hover`] for a source still arriving (pass only its complete lines): each node,
/// edge and frame new since the last build comes in on its own, and the rest glide into place.
/// The diagram only grows: what's drawn keeps its order and place, as far as what's new leaves
/// room, and no gap closes.
pub fn render_streaming(src: &str, style: &DiagramStyle, hover: Hover, color: Color) -> Option<El> {
    render_inner(src, style, hover, color, Mode::Growing).ok()
}

/// [`render_streaming`] for the whole source once it has all arrived: laid out as
/// [`render_with_hover`] lays it out, so the diagram settles there in one glide, while what's
/// new since the last build still comes in on its own.
pub fn render_streamed(src: &str, style: &DiagramStyle, hover: Hover, color: Color) -> Option<El> {
    render_inner(src, style, hover, color, Mode::Settled).ok()
}

/// A diagram's title and drawing without its card, for a viewer that frames and scales it
/// itself (a lightbox whose frame stays the card's size while the drawing grows).
#[non_exhaustive]
pub struct Drawing {
    pub el: El,
    /// The points `el` takes.
    pub size: [f32; 2],
    /// The fill and border of the card it would draw in, for the viewer's frame.
    pub surface: Color,
    pub surface_border: Color,
    scene: std::rc::Rc<Scene>,
    style: DiagramStyle,
}

impl Drawing {
    pub(crate) fn new(el: El, size: [f32; 2], scene: std::rc::Rc<Scene>, style: DiagramStyle) -> Self {
        Self { el, size, surface: style.surface, surface_border: style.surface_border, scene, style }
    }

    /// Serializes this already-laid-out diagram (including its fitted scale, title, paths, and
    /// measured `<text>` labels) as a static, self-contained framed-card SVG document.
    pub fn to_svg(&self) -> String {
        rune_diagram::svg(&self.scene, &self.style, true, fonts())
    }

    /// Like [`Self::to_svg`], without the surrounding surface card frame or card padding.
    pub fn to_svg_bare(&self) -> String {
        rune_diagram::svg(&self.scene, &self.style, false, fonts())
    }
}

/// [`render_with_hover`]'s title and drawing alone, laid out and fitted for `style.max_width`
/// as its card would be.
pub fn render_drawing(src: &str, style: &DiagramStyle, hover: Hover, color: Color) -> Option<Drawing> {
    try_render_drawing(src, style, hover, color).ok()
}

/// Like [`render_drawing`], returning a [`MermaidError`] explaining why `src` produced no diagram.
pub fn try_render_drawing(src: &str, style: &DiagramStyle, hover: Hover, color: Color) -> Result<Drawing, MermaidError> {
    let hover = (hover != Hover::Off).then_some((hover, color));
    let scene = scenes::built(src, style, hover, None).0?;
    let (el, size) = element::drawing(&scene, None);
    Ok(Drawing::new(el, size, scene, *style))
}

/// Renders `src` in `style` as a static, self-contained framed-card SVG document (surface fill,
/// border, padding, title, fitted scale/viewBox, paths, and measured `<text>` labels, with no
/// scripts, images, external fonts, or `url()` references), or `None` when `src` is outside the
/// supported subset.
pub fn render_svg(src: &str, style: &DiagramStyle) -> Option<String> {
    try_render_svg(src, style).ok()
}

/// Like [`render_svg`], returning a [`MermaidError`] explaining why `src` produced no diagram.
pub fn try_render_svg(src: &str, style: &DiagramStyle) -> Result<String, MermaidError> {
    let scene = scenes::built(src, style, None, None).0?;
    Ok(rune_diagram::svg(&scene, style, true, fonts()))
}

/// Like [`render_svg`], emitting only the title and fitted diagram without the card frame or
/// card padding.
pub fn render_svg_bare(src: &str, style: &DiagramStyle) -> Option<String> {
    try_render_svg_bare(src, style).ok()
}

/// Like [`render_svg_bare`], returning a [`MermaidError`] explaining why `src` produced no
/// diagram.
pub fn try_render_svg_bare(src: &str, style: &DiagramStyle) -> Result<String, MermaidError> {
    let scene = scenes::built(src, style, None, None).0?;
    Ok(rune_diagram::svg(&scene, style, false, fonts()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Laid out afresh and drawn the frame it mounts.
    Still,
    /// Laid out afresh; what's new comes in on its own.
    Settled,
    /// Held to the build one line shorter ([`rune_diagram::lay_out_growing`]); what's new comes in on its own.
    Growing,
}

fn render_inner(src: &str, style: &DiagramStyle, hover: Hover, color: Color, mode: Mode) -> Result<El, MermaidError> {
    let hover = (hover != Hover::Off).then_some((hover, color));
    let scene = if mode == Mode::Growing { scenes::growing(src, style, hover) } else { scenes::built(src, style, hover, None).0 };
    scene.map(|s| element::card(&s, style, mode != Mode::Still))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod error_tests;

#[cfg(test)]
mod growing_tests;
