//! A laid-out [`Scene`] as Rune elements: one per piece, label and hover group, each keyed by
//! what it is.

use rune::{Align, Color, El, Shape, TextHighlight, Transition, canvas, col, el, text};
use rune_diagram::{CARD_PAD, DiagramStyle, Kind, Label, Op, Piece, Scene, TITLE_GAP};

use crate::measure::spans;

pub(crate) type Marks<'a> = Option<&'a dyn Fn(&str) -> Vec<TextHighlight>>;

fn marked(el: El, key: &str, marks: Marks<'_>) -> El {
    if let Some(paint) = marks { el.text_highlights(paint(key)) } else { el }
}

fn align(a: rune_diagram::Align) -> Align {
    match a {
        rune_diagram::Align::Start => Align::Start,
        rune_diagram::Align::Center => Align::Center,
        rune_diagram::Align::End => Align::End,
    }
}

/// The diagram card. `streaming`: its source is still arriving, so each node, edge and frame
/// new since the last build comes in on its own ([`enter`]); otherwise
/// everything shows the frame it mounts.
pub(crate) fn card(scene: &Scene, paint: &DiagramStyle, streaming: bool) -> El {
    let still = |t: Transition| if streaming { t } else { Transition::none() };
    let mut card = col()
        .w_full()
        .items_center()
        .padding(CARD_PAD)
        .radius(6.0)
        .fill(paint.surface)
        .border(0.5, paint.surface_border)
        .clip_rounded(6.0)
        .animate_layout()
        .transition(still(Transition::opacity()));
    if scene.size[0] > paint.room() + 0.5 {
        // Shrunk as far as `min_scale` lets it and still too wide: its sides fade out under
        // the card's padding rather than stopping at a hard edge.
        card = card.clip_fade(CARD_PAD, 0.0, CARD_PAD, 0.0);
    }
    if let Some(title) = title_el(scene, streaming, None) {
        card = card.gap(TITLE_GAP).child(title);
    }
    card.child(diagram_el(scene, streaming, None))
}

/// The title and drawing without the card around them, and the size they take.
pub(crate) fn drawing(scene: &Scene, marks: Marks<'_>) -> (El, [f32; 2]) {
    let mut size = scene.size;
    let mut out = col().items_center();
    if let Some(title) = title_el(scene, false, marks) {
        let t = scene.title.as_ref().map_or([0.0; 2], |t| t.size);
        size = [size[0].max(t[0] + 2.0), size[1] + t[1] + TITLE_GAP];
        out = out.gap(TITLE_GAP).child(title);
    }
    (out.child(diagram_el(scene, false, marks)), size)
}

fn title_el(scene: &Scene, streaming: bool, marks: Marks<'_>) -> Option<El> {
    let still = if streaming { Transition::opacity() } else { Transition::none() };
    scene.title.as_ref().map(|t| marked(text(t.text.clone()).key("title").font(t.font).color(t.color).transition(still), "title", marks))
}

fn diagram_el(scene: &Scene, streaming: bool, marks: Marks<'_>) -> El {
    let [w, h] = scene.full;
    let still = |t: Transition| if streaming { t } else { Transition::none() };
    // Fit destinations before springing them. Multiplying a springing canvas size by a
    // second, shrinking scale spring makes edges overshoot and reverse between updates.
    let scale = scene.scale;
    let mut body = el().key("fit").absolute(0.0, 0.0).size(scene.size[0], scene.size[1]).transition(Transition::none());
    for p in &scene.pieces {
        // Shapes and lines draw what the labels and the figure's description say.
        body = body.child(piece(p, streaming, scale).a11y_hidden());
    }
    let label = |l: &Label, color: Color| {
        // A point of slack so rounding never breaks a measured line.
        let mut t = text(l.text.clone()).font(l.font).color(color).align(align(l.align)).w(l.size[0] + 2.0);
        if !l.code.is_empty() {
            t = t.spans(spans(&l.code, l.font, Some(scene.pill))).span_radius(3.0);
        }
        if l.wrap { t.wrap() } else { t }
    };
    // Labels and hover groups are placed by offset, as pieces are ([`piece`]).
    for (l, (key, kind)) in scene.labels.iter().zip(&scene.label_keys) {
        let (enter, delay) = kind.map_or((Transition::opacity(), 0.0), |k| label_enter(k));
        let mut t = marked(label(l, l.color), key, marks).absolute(0.0, 0.0).offset((l.at[0] - 1.0) * scale, l.at[1] * scale).origin(0.0, 0.0).scale(scale).key(key.clone()).transition(still(enter));
        if streaming && delay > 0.0 {
            t = t.enter_delay(delay);
        }
        body = body.child(t);
    }
    // Over the labels, so a lit label's backing covers the one it lights. Unlit until
    // hovered, so they never animate in and their drawing moves at once. One a streaming
    // rebuild drops fades out, unseen, rather than cutting.
    for s in &scene.hovers {
        let r = s.rect;
        let mut glow = el()
            .absolute(-r[0] * scale, -r[1] * scale)
            .size(w, h)
            .origin(0.0, 0.0)
            .scale(scale)
            .group_opacity(0.0, 1.0)
            .instant_changes()
            .transition(Transition::none())
            .child(canvas(s.lit.clone()).key("lit").absolute(0.0, 0.0).size(w, h).transition(Transition::none()));
        for &i in &s.labels {
            if let Some(l) = scene.labels.get(i) {
                let t = marked(label(l, scene.lit), &scene.label_keys[i].0, marks);
                glow = glow.child(t.absolute(l.at[0] - 1.0, l.at[1]).key(format!("t{i}")).transition(Transition::none()));
            }
        }
        let exit = if streaming { Transition { insertion: rune::Effect::IDENTITY, ..Transition::opacity() } } else { Transition::none() };
        body = body.child(el().key(s.key.clone()).absolute(0.0, 0.0).offset(r[0] * scale, r[1] * scale).size(r[2] * scale, r[3] * scale).hover_group().transition(exit).child(glow).a11y_hidden());
    }
    el().key("diagram").size(scene.size[0], scene.size[1]).transition(still(Transition::opacity())).child(body)
}

/// How a piece of this kind enters while its diagram streams in.
fn enter(kind: Kind) -> Transition {
    match kind {
        Kind::Node => Transition::scale(0.96),
        Kind::Edge => Transition::draw(),
        Kind::Frame => Transition::opacity(),
    }
}

/// How a label of this kind enters: an edge's after its line is under way.
fn label_enter(kind: Kind) -> (Transition, f32) {
    match kind {
        Kind::Node => (Transition::scale(0.96), 0.0),
        Kind::Edge => (Transition::opacity(), 0.12),
        Kind::Frame => (Transition::opacity(), 0.0),
    }
}

/// Placed by offset, not layout: a reply's growth row snaps the layout of what it holds, but an
/// offset still springs, so a piece glides to its new place there too.
fn piece(p: &Piece, streaming: bool, scale: f32) -> El {
    let enter = match p.kind {
        Some(k) if streaming => enter(k),
        None if streaming => Transition::opacity(),
        _ => Transition::none(),
    };
    // Coordinates stretch with the piece, so a frame or lifeline that grows springs to its new
    // size instead of jumping. A stroke's width doesn't, so it shrinks here with the rest.
    let shape = p.ops.iter().fold(Shape::new(), |s, op| match op {
        Op::Fill(points, color) => s.fill(points.clone(), *color),
        Op::Stroke { points, closed, width, cap, color } => s.stroke_with(points.clone(), *closed, *width * scale, *cap, *color),
    });
    canvas(shape.view_box(p.size[0], p.size[1])).key(p.key.clone()).absolute(0.0, 0.0).offset(p.at[0] * scale, p.at[1] * scale).size(p.size[0] * scale, p.size[1] * scale).transition(enter)
}

#[cfg(test)]
#[path = "element_tests.rs"]
mod tests;
