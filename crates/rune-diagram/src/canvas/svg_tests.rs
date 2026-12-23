use crate::{DiagramStyle, scene, tests::fonts};

fn render_svg(src: &str, style: &DiagramStyle) -> Option<String> {
    scene(src, style, None).map(|s| crate::svg(&s, style, true, fonts()))
}

fn render_svg_bare(src: &str, style: &DiagramStyle) -> Option<String> {
    scene(src, style, None).map(|s| crate::svg(&s, style, false, fonts()))
}

fn parse_viewbox(svg: &str) -> [f32; 4] {
    let needle = "viewBox=\"";
    let start = svg.find(needle).expect("viewBox present") + needle.len();
    let end = start + svg[start..].find('"').expect("closing quote");
    let nums: Vec<f32> = svg[start..end]
        .split_whitespace()
        .map(|s| s.parse::<f32>().expect("numeric viewBox entry"))
        .collect();
    assert_eq!(nums.len(), 4, "viewBox has 4 numbers: {:?}", &svg[start..end]);
    [nums[0], nums[1], nums[2], nums[3]]
}

fn assert_static_safe(svg: &str) {
    assert!(svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#), "svg root: {svg}");
    assert!(svg.trim_end().ends_with("</svg>"), "svg closes cleanly");
    let lower = svg.to_ascii_lowercase();
    for forbidden in ["<script", "<image", "<foreignobject", "@font-face", "url(", "javascript:"] {
        assert!(!lower.contains(forbidden), "svg must not contain {forbidden:?}");
    }
}

#[test]
fn render_svg_emits_framed_card_with_paths_labels_and_title() {
    let src = "---\ntitle: Auth <Flow> & \"Check\"\n---\nflowchart LR\n  A[Start] --> B[End & Done]\n";
    let style = DiagramStyle::neutral(false);
    let svg = render_svg(src, &style).expect("supported flowchart renders to svg");
    assert_static_safe(&svg);

    let vb = parse_viewbox(&svg);
    assert_eq!([vb[0], vb[1]], [0.0, 0.0]);
    assert!(vb[2] > 40.0 && vb[3] > 40.0, "positive viewBox: {vb:?}");

    // Framed card rect with rounded corners, fill, and border.
    assert!(svg.contains(r#"<rect x="0.25" y="0.25""#), "framed card rect present");
    assert!(svg.contains(r#"rx="6" ry="6""#), "card corner radius present");
    assert!(svg.contains(r#"stroke-width="0.5""#), "card border stroke present");

    // Escaped title and node labels, plus fill and stroke paths.
    assert!(svg.contains("Auth &lt;Flow&gt; &amp; &quot;Check&quot;"), "title XML-escaped");
    assert!(svg.contains(">Start</text>"), "Start label present");
    assert!(svg.contains(">End &amp; Done</text>"), "End label XML-escaped");
    assert!(svg.contains("<path d=\"M"), "vector paths present");
    assert!(svg.contains("fill=\"none\" stroke="), "stroke paths present");
}

#[test]
fn bare_variant_omits_card_frame_and_reduces_viewbox_by_card_padding() {
    let src = "flowchart TD
  A[One] --> B[Two]
";
    let style = DiagramStyle::neutral(false);
    let framed = render_svg(src, &style).expect("framed");
    let bare = render_svg_bare(src, &style).expect("bare");
    assert_static_safe(&bare);

    assert!(framed.contains("<rect "), "framed has card rect");
    assert!(!bare.contains("<rect "), "bare omits card rect");

    let fvb = parse_viewbox(&framed);
    let bvb = parse_viewbox(&bare);
    assert!(((fvb[2] - bvb[2]) - 32.0).abs() < 0.25, "width diff is 2*CARD_PAD: {fvb:?} vs {bvb:?}");
    assert!(((fvb[3] - bvb[3]) - 32.0).abs() < 0.25, "height diff is 2*CARD_PAD: {fvb:?} vs {bvb:?}");
}

#[test]
fn multiline_labels_emit_tspans_with_increasing_baselines() {
    let src = "flowchart TD
  A[Line One<br/>Line Two<br/>Line Three]
";
    let style = DiagramStyle::neutral(false);
    let svg = render_svg(src, &style).expect("renders multiline label");
    assert_static_safe(&svg);
    assert!(svg.contains("<tspan "), "multi-line label uses tspans");
    assert!(svg.contains(">Line One</tspan>"));
    assert!(svg.contains(">Line Two</tspan>"));
    assert!(svg.contains(">Line Three</tspan>"));
}

#[test]
fn sequence_state_and_pie_diagrams_serialize_safely_in_light_and_dark_themes() {
    let cases = [
        "sequenceDiagram
  Alice->>Bob: Hello
  Bob-->>Alice: Hi
",
        "stateDiagram-v2
  [*] --> Idle
  Idle --> Active : start
",
        "pie title Pets\n  \"Cats\" : 60\n  \"Dogs\" : 40\n",
    ];
    let light = DiagramStyle::neutral(false);
    let dark = DiagramStyle::neutral(true);
    for src in cases {
        let l = render_svg(src, &light).expect("light svg");
        let d = render_svg(src, &dark).expect("dark svg");
        assert_static_safe(&l);
        assert_static_safe(&d);
        assert!(l.contains("<path ") && l.contains("<text "), "both geometry and text present");
        assert_ne!(l, d, "light and dark styles produce distinct svg fills");
    }
}

#[test]
fn unsupported_or_empty_mermaid_returns_none() {
    let style = DiagramStyle::neutral(false);
    assert!(render_svg("", &style).is_none());
    assert!(render_svg("notADiagram
  foo", &style).is_none());
    assert!(render_svg_bare("unknownKind", &style).is_none());
}

/// Labels that read as code, and file names inside prose, are set in the monospace face; prose
/// flowcharts keep the sans face throughout.
#[test]
fn code_labels_serialize_in_monospace() {
    let style = crate::DiagramStyle::neutral(true);
    let code = render_svg("flowchart LR\n  A[\"past = tokens.slice(0, i + 1)\"] --> B[\"weights = normalize(scores)\"]", &style).expect("draws");
    assert!(code.contains(r#"<tspan font-family="ui-monospace"#), "{code}");
    assert!(code.contains("past = tokens.slice(0, i + 1)"), "{code}");
    let mixed = render_svg("flowchart TD\n  A[\"reads `config.toml` first\"] --> B[environment.ts]", &style).expect("draws");
    assert!(mixed.contains(">config.toml</tspan>") && !mixed.contains('`'), "{mixed}");
    let prose = render_svg("flowchart TD\n  A[Event arrives] -->|yes| B[Close stream]", &style).expect("draws");
    assert!(!prose.contains("monospace"), "{prose}");
}
