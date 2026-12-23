use super::*;
use crate::canvas::Op;
use crate::{DiagramStyle, scene};

fn cubic(a: [f32; 2], b: [f32; 2]) -> Vec<[f32; 2]> {
    curve_with_slopes(&[a, b], &[0.0, 0.0])
}

fn curve(anchors: &[[f32; 2]]) -> Vec<[f32; 2]> {
    curve_with_slopes(anchors, &anchor_slopes(anchors))
}

/// The largest turn between consecutive segments of `pts`, in degrees.
fn sharpest_turn(pts: &[[f32; 2]]) -> f32 {
    let dirs: Vec<f32> = pts.windows(2).filter(|w| crate::canvas::dist(w[0], w[1]) > 1e-3).map(|w| (w[1][1] - w[0][1]).atan2(w[1][0] - w[0][0])).collect();
    dirs.windows(2)
        .map(|d| {
            let mut a = (d[1] - d[0]).to_degrees().abs();
            if a > 180.0 {
                a = 360.0 - a;
            }
            a
        })
        .fold(0.0, f32::max)
}

#[test]
fn curves_leave_and_arrive_along_the_rank_axis() {
    let pts = curve(&[[0.0, 0.0], [40.0, 100.0], [40.0, 200.0]]);
    assert_eq!(pts.first(), Some(&[0.0, 0.0]));
    assert_eq!(pts.last(), Some(&[40.0, 200.0]));
    let (a, b) = (pts[0], pts[1]);
    assert!((b[0] - a[0]).abs() < (b[1] - a[1]).abs() * 0.05, "leaves straight down: {a:?} → {b:?}");
    assert!(sharpest_turn(&pts) < 6.0, "no kink where the segments meet: {}", sharpest_turn(&pts));
    assert_eq!(cubic([5.0, 0.0], [5.0, 90.0]).len(), 2, "an aligned pair is one straight segment");
}

#[test]
fn flowchart_edges_draw_without_kinks() {
    let src = "flowchart TD\n  A[Audio] --> B[Parakeet writes text<br/>'went to the capuchin']\n  B --> C{Any word that looks<br/>or sounds like a term?}\n  C -- no --> F[Paste as is]\n  C -- \"capuchin ≈ Cappuccino\" --> D[Score the same audio twice:<br/>as 'capuchin' and as 'Cappuccino']\n  D --> E{Cappuccino score + boost<br/>≥ capuchin score?}\n  E -- yes --> G[Write Cappuccino]\n  E -- no --> F";
    let paint = DiagramStyle::neutral(true);
    let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse(src) else { panic!() };
    let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
    let lines: Vec<&Vec<[f32; 2]>> = c.ops.iter().filter_map(|op| match op {
        Op::Stroke { points, closed: false, color, .. } if *color == paint.line => Some(points),
        _ => None,
    }).collect();
    assert_eq!(lines.len(), 11, "one stroke per edge, broken around its label");
    for l in lines {
        assert!(sharpest_turn(l) < 12.0, "edge turns {}° at once: {l:?}", sharpest_turn(l));
    }
    assert_eq!(c.traces.len(), 7, "every edge keeps a trace for hover");
    assert!(scene(src, &paint, None).is_some());
}

#[test]
fn arrows_point_into_the_node_they_reach() {
    let paint = DiagramStyle::neutral(true);
    let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse("flowchart TD\n  A[Audio] --> B[Parakeet]") else { panic!() };
    let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
    let head = c.ops.iter().find_map(|op| match op {
        Op::Fill(p, col) if *col == paint.line && p.len() == 3 => Some(p.clone()),
        _ => None,
    });
    let tip = head.expect("an arrowhead")[0];
    let b_top = c.regions[1].iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    assert!((tip[1] - b_top).abs() < 0.5, "tip {tip:?} on B's top {b_top}");
}

#[test]
fn long_edges_stay_clear_of_the_nodes_they_pass() {
    let paint = DiagramStyle::neutral(true);
    let src = "flowchart TD\n  A[Audio] --> B[Parakeet writes text]\n  B --> C{Any word that looks<br/>or sounds like a term?}\n  C -- no --> F[Paste as is]\n  C -- \"capuchin ≈ Cappuccino\" --> D[Score the same audio twice:<br/>as 'capuchin' and as 'Cappuccino']\n  D --> E{Cappuccino score + boost<br/>≥ capuchin score?}\n  E -- yes --> G[Write Cappuccino]\n  E -- no --> F";
    let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse(src) else { panic!() };
    let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
    let (d, e) = (&c.regions[4], &c.regions[5]);
    let lines: Vec<&Vec<[f32; 2]>> = c.ops.iter().filter_map(|op| match op {
        Op::Stroke { points, closed: false, color, .. } if *color == paint.line => Some(points),
        _ => None,
    }).collect();
    // The long "no" edge, C to F, in two runs around its label.
    for w in lines[2..4].iter().flat_map(|l| l.windows(2)) {
        for k in 0..=8 {
            let p = crate::canvas::lerp(w[0], w[1], k as f32 / 8.0);
            assert!(!inside(d, p) && !inside(e, p), "the long \"no\" edge crosses a node at {p:?}");
        }
    }
}

#[test]
fn labels_break_the_line_instead_of_covering_it() {
    let rect = [10.0, 40.0, 30.0, 60.0];
    let runs = crate::layout::connector::outside(&[[20.0, 0.0], [20.0, 50.0], [20.0, 100.0]], rect);
    assert_eq!(runs.len(), 2);
    assert!((runs[0].last().unwrap()[1] - 40.0).abs() < 0.1 && (runs[1][0][1] - 60.0).abs() < 0.1, "{runs:?}");
    assert_eq!(crate::layout::connector::outside(&[[0.0, 0.0], [0.0, 9.0]], rect).len(), 1, "a curve that misses the label is whole");
}

#[test]
fn every_direction_draws_smooth_edges_that_reach_their_nodes() {
    let paint = DiagramStyle::neutral(true);
    for dir in ["TD", "BT", "LR", "RL"] {
        let src = format!("flowchart {dir}\n  A[Start] --> B[Left]\n  A --> C[Right]\n  B --> D[End]\n  C -- label --> D\n  A --> D");
        let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse(&src) else { panic!() };
        let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
        let mut lines = 0;
        for op in &c.ops {
            if let Op::Stroke { points, closed: false, color, .. } = op
                && *color == paint.line
            {
                lines += 1;
                assert!(sharpest_turn(points) < 12.0, "{dir}: edge turns {}° at once", sharpest_turn(points));
            }
        }
        assert!(lines >= 5, "{dir}: {lines} strokes");
        let tips: Vec<[f32; 2]> = c.ops.iter().filter_map(|op| match op {
            Op::Fill(p, col) if *col == paint.line && p.len() == 3 => Some(p[0]),
            _ => None,
        }).collect();
        assert_eq!(tips.len(), 5, "{dir}: one arrowhead per edge");
        for t in tips {
            let touching = c.regions.iter().any(|r| (0..r.len()).any(|k| seg_dist(t, r[k], r[(k + 1) % r.len()]) < 1.0));
            assert!(touching, "{dir}: arrow tip {t:?} doesn't touch a node");
        }
    }
}

#[test]
fn lr_single_incoming_arrows_center_vertically_on_target_nodes() {
    let paint = DiagramStyle::neutral(true);
    let src = "flowchart LR\n  subgraph S1[\"Backend\"]\n    D[diff] --> I[core]\n    I --> O[ops]\n    O --> M[tools]\n  end\n  subgraph S2[\"Admin\"]\n    E[drawer]\n    R[models]\n  end\n  I --> E\n  I --> R";
    let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse(src) else { panic!() };
    let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
    let tips: Vec<[f32; 2]> = c.ops.iter().filter_map(|op| match op {
        Op::Fill(p, col) if *col == paint.line && p.len() == 3 => Some(p[0]),
        _ => None,
    }).collect();
    assert_eq!(tips.len(), 5, "one arrowhead per edge");
    // Every target node receives a single arrow, so every arrowhead tip should land at the
    // vertical centre of the node it touches instead of its top or bottom corner.
    for tip in tips {
        let region = c.regions.iter().find(|r| (0..r.len()).any(|k| seg_dist(tip, r[k], r[(k + 1) % r.len()]) < 1.0)).expect("tip touches a node");
        let min_y = region.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let max_y = region.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let mid_y = (min_y + max_y) / 2.0;
        assert!((tip[1] - mid_y).abs() < 0.5, "arrow tip {tip:?} off vertical centre {mid_y} of [{min_y}..{max_y}]");
    }
}

#[test]
fn multi_bend_curve_flows_through_monotonic_bends_without_flat_shelves() {
    // Monotonic descent p0 -> p1 -> p2, then monotonic ascent p2 -> p3 -> p4: interior pass-through
    // bends (p1, p3) keep non-zero Hermite slope instead of flattening into horizontal shelves.
    let anchors = [[0.0, 0.0], [20.0, 40.0], [50.0, 100.0], [25.0, 160.0], [0.0, 200.0]];
    let slopes = anchor_slopes(&anchors);
    assert_eq!(slopes[0], 0.0, "leaves square along rank axis");
    assert_eq!(slopes[4], 0.0, "arrives square along rank axis");
    assert_eq!(slopes[2], 0.0, "local extremum flattens cleanly");
    assert!(slopes[1] > 0.3, "descending bend keeps forward slope: {}", slopes[1]);
    assert!(slopes[3] < -0.3, "ascending bend keeps return slope: {}", slopes[3]);
    let pts = curve(&anchors);
    assert!(sharpest_turn(&pts) < 12.0, "smooth without kinks: {}", sharpest_turn(&pts));
}

#[test]
fn bypass_edges_glide_along_one_level_lane_without_wobble() {
    let paint = DiagramStyle { max_width: 1600.0, ..DiagramStyle::neutral(true) };
    for (dir, across) in [("LR", true), ("RL", true), ("TD", false), ("BT", false)] {
        let src = format!("flowchart {dir}\n  A[Start] --> B[Left]\n  A --> C[Right]\n  B --> D[End]\n  C -- label --> D\n  A --> D");
        let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse(&src) else { panic!() };
        let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
        // Edge 4 (`A --> D`) bypasses `Right` via one level lane: its cross-axis coordinate
        // moves monotonically out to the bypass lane, holds level, and moves monotonically back.
        let bypass = &c.traces[4].line;
        assert!(sharpest_turn(bypass) < 10.0, "{dir}: bypass turns {}° at once", sharpest_turn(bypass));
        let cross = usize::from(across);
        let max_c = bypass.iter().map(|p| p[cross]).fold(f32::MIN, f32::max);
        let flat_span = bypass
            .windows(2)
            .filter(|w| (w[0][cross] - max_c).abs() < 0.1 && (w[1][cross] - max_c).abs() < 0.1)
            .map(|w| crate::canvas::dist(w[0], w[1]))
            .sum::<f32>();
        assert!(flat_span > if across { 20.0 } else { 4.0 }, "{dir}: bypass holds a clean level lane ({flat_span} pt)");
        // Unimodal detour: descends smoothly to `max_c`, holds level, then ascends smoothly back
        // without any intermediate dip or reversal.
        let mut peaked = false;
        for w in bypass.windows(2) {
            let dc = w[1][cross] - w[0][cross];
            if dc < -1e-3 {
                peaked = true;
            } else if dc > 1e-3 {
                assert!(!peaked, "{dir}: bypass wobbles after reaching lane: {w:?}");
            }
        }

        // Subgraph bypasses (`start --> finish` and `aside --> finish`) also enter/exit their
        // lanes smoothly instead of kinking at adjacent half-ranks.
        let sub = format!("flowchart {dir}\n  A[start] --> B[finish]\n  subgraph S[In between]\n    M1[one] --> M2[two] --> M3[three]\n  end\n  A --> M1\n  M3 --> B\n  A --> C[aside] --> B");
        let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(sf), .. }) = crate::parse(&sub) else { panic!() };
        let sc = crate::graph::flowchart::draw_canvas(&sf, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
        for t in &sc.traces {
            assert!(sharpest_turn(&t.line) < 9.0, "{dir}: subgraph edge {:?} turns {}°", t.ends, sharpest_turn(&t.line));
        }
    }
}

#[test]
fn a_lone_arrow_meets_a_diamond_at_its_point() {
    let paint = DiagramStyle::neutral(true);
    for src in ["flowchart TD\n  A[A long name to start from] --> B{Ready?}\n  B --> C[Go]\n  B --> D[Wait here a while]", "flowchart LR\n  A[Start] --> B{Ready?}\n  B --> C[Go]\n  B --> D[Wait]"] {
        let Some(crate::Parsed { diagram: crate::Diagram::Flowchart(f), .. }) = crate::parse(src) else { panic!() };
        let c = crate::graph::flowchart::draw_canvas(&f, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
        let tip = c.ops.iter().find_map(|op| match op {
            Op::Fill(p, col) if *col == paint.line && p.len() == 3 => Some(p[0]),
            _ => None,
        });
        let tip = tip.expect("an arrowhead");
        let nearest = c.regions[1].iter().map(|&p| dist(p, tip)).fold(f32::MAX, f32::min);
        assert!(nearest < 0.5, "the tip {tip:?} is {nearest} off the diamond's point");
    }
}

/// The long "no" edge used to run behind the label its neighbour's line had moved.
#[test]
fn edges_keep_clear_of_labels_where_they_end_up() {
    let paint = DiagramStyle::neutral(true);
    for src in [
        "flowchart TD\n  B[Text] --> C{Any word that looks<br/>or sounds like a term?}\n  C -- no --> F[Paste as is]\n  C -- \"capuchin ≈ Cappuccino\" --> D[Score the same audio twice:<br/>as 'capuchin' and as 'Cappuccino']\n  D --> E{Better?}\n  E -- yes --> G[Write]\n  E -- no --> F",
        "stateDiagram-v2\n  Queued --> Running: claimed\n  Running --> Waiting: asks a question\n  Waiting --> Running: answered\n  Running --> Done: finished\n  Running --> Failed: provider error\n  Failed --> Queued: retry",
    ] {
        let s = scene(src, &paint, Some((crate::Hover::Edges, paint.text))).expect("draws");
        let labels = s.labels.iter().zip(&s.label_keys).filter(|(_, k)| k.1 == Some(crate::Kind::Edge));
        for (l, (key, _)) in labels {
            let own = key.split('.').next().unwrap();
            for p in s.pieces.iter().filter(|p| p.kind == Some(crate::Kind::Edge) && p.key != own) {
                let hit = p.ops.iter().any(|op| matches!(op, Op::Stroke { points, .. } if points.iter().any(|q| {
                    let q = [q[0] + p.at[0], q[1] + p.at[1]];
                    q[0] > l.at[0] && q[0] < l.at[0] + l.size[0] && q[1] > l.at[1] && q[1] < l.at[1] + l.size[1]
                })));
                assert!(!hit, "{} runs through {:?}", p.key, l.text);
            }
        }
    }
}

/// "retry" is laid out outside "provider error", and a shortcut from its label back to `Failed`
/// used to cut across that edge on the inside.
#[test]
fn a_shortcut_stays_on_the_side_the_layout_chose() {
    let paint = DiagramStyle::neutral(true);
    let src = "stateDiagram-v2\n  [*] --> Queued\n  Queued --> Running: claimed\n  Running --> Waiting: asks a question\n  Waiting --> Running: answered\n  Running --> Done: finished\n  Running --> Failed: provider error\n  Failed --> Queued: retry\n  Done --> [*]";
    let s = scene(src, &paint, None).expect("draws");
    let line = |key: &str| -> Vec<[[f32; 2]; 2]> {
        let p = s.pieces.iter().find(|p| p.key == key).unwrap_or_else(|| panic!("no edge {key}"));
        let at = |q: [f32; 2]| [q[0] + p.at[0], q[1] + p.at[1]];
        p.ops.iter().filter_map(|op| match op {
            Op::Stroke { points, .. } => Some(points),
            Op::Fill(..) => None,
        }).flat_map(|points| points.windows(2).map(|w| [at(w[0]), at(w[1])])).collect()
    };
    let side = |[a, b]: [[f32; 2]; 2], p: [f32; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let crosses = |a: [[f32; 2]; 2], b: [[f32; 2]; 2]| side(a, b[0]) * side(a, b[1]) < 0.0 && side(b, a[0]) * side(b, a[1]) < 0.0;
    let (retry, error) = (line("e:Failed>Queued"), line("e:Running>Failed"));
    assert!(!retry.iter().any(|&a| error.iter().any(|&b| crosses(a, b))), "retry crosses provider error");
}
