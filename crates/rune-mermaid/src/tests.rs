use rune::{Color, TextStyle};
use rune_diagram::{Code, lay_out};

use super::*;
use crate::measure::{fonts, spans};

/// Seven lanes with long names: wider than a 420-point column even at 75%.
const WIDE_SEQUENCE: &str = "sequenceDiagram\n  autonumber\n  participant B as Browser on a laptop\n  participant E as Edge cache in front\n  participant A as Auth service cluster\n  participant P as Payments API server\n  participant W as Billing worker pool\n  participant S as Search index shard\n  participant L as Long-running audit log\n  B->>E: a request arrives at the edge\n  E->>A: is this session token still valid?\n  A-->>E: yes, here is the account scope\n  E->>P: forward the call with its scope\n  P->>W: enqueue the invoice with the scope\n  W->>S: index the invoice\n  S-->>W: ok\n  W->>L: record the change\n  W-->>P: done\n  P-->>E: the response";

/// The bare drawing is the card's drawing without the card: the same size, plus its title.
#[test]
fn a_drawing_is_the_card_without_its_padding() {
    let mut roomy = DiagramStyle::neutral(true);
    roomy.max_width = 4000.0;
    let full = lay_out(WIDE_SEQUENCE, &roomy, None, fonts()).expect("draws");
    let d = render_drawing(WIDE_SEQUENCE, &roomy, Hover::Off, roomy.text).expect("draws");
    assert_eq!(d.size, full.size);
    let titled = format!("---\ntitle: Checkout\n---\n{WIDE_SEQUENCE}");
    let t = render_drawing(&titled, &roomy, Hover::Off, roomy.text).expect("draws");
    assert!(t.size[1] > d.size[1] + 20.0 && t.size[0] >= d.size[0], "the title adds a line: {:?} {:?}", t.size, d.size);
}

#[test]
fn drawing_and_drawing_model_to_svg_match_render_svg_and_preserve_fitted_scale() {
    let src = "flowchart TD
  Root --> A[Alpha Service] & B[Beta Gateway] & C[Gamma Router] & D[Delta Worker] & E[Epsilon Store]
";
    let mut style = DiagramStyle::neutral(false);
    style.max_width = 240.0;
    style = style.min_scale(0.2);

    let direct = render_svg(src, &style).expect("render_svg");
    let drawing = render_drawing(src, &style, Hover::Edges, style.text).expect("render_drawing");
    let model = prepare_drawing(src, &style, Hover::Edges, style.text).expect("prepare_drawing");

    let from_drawing = drawing.to_svg();
    let from_model = model.to_svg();
    assert_eq!(from_drawing, direct, "Drawing::to_svg matches render_svg");
    assert_eq!(from_model, direct, "DrawingModel::to_svg matches render_svg");
    assert_eq!(drawing.to_svg_bare(), model.to_svg_bare(), "bare outputs match");

    // Wide LR diagram scaled down to fit max_width carries scale(...) in its transform.
    assert!(from_drawing.contains("scale("), "fitted diagram includes scale transform: {from_drawing}");
    assert!(drawing.size[0] <= style.max_width, "the drawing fits its column: {:?}", drawing.size);
}

#[test]
fn spans_are_mono_with_a_pill_only_inside_prose() {
    let font = TextStyle::new(13.0, 400.0);
    let bg = Color::WHITE.alpha(0.1);
    let code = |whole| Code { ranges: std::iter::once(0..14).collect(), whole };
    let part = spans(&code(false), font, Some(bg));
    assert!(part[0].mono && part[0].bg == Some(bg) && part[0].size == Some(12.0));
    assert!(spans(&code(true), font, Some(bg))[0].bg.is_none());
}

#[test]
fn the_scene_cache_tells_styles_apart_by_their_item_cap() {
    let def = DiagramStyle::neutral(true);
    let chain: String = (0..209).map(|i| format!("  N{i} --> N{}\n", i + 1)).collect();
    let src = format!("flowchart TD\n{chain}");
    assert!(scenes::built(&src, &def, None, None).0.is_err());
    assert!(scenes::built(&src, &def.max_items(1_000), None, None).0.is_ok());
    assert!(scenes::built(&src, &def, None, None).0.is_err());
}
