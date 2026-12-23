use rune::{Color, Cx, El, ElementInfo, Env, Runtime, col};

use crate::{DiagramStyle, Hover, render_streaming, render_with_hover, scenes};

const ONE: &str = "graph TD\n  A[Start] --> B[Check]\n";
const TWO: &str = "graph TD\n  A[Start] --> B[Check]\n  B --> C[Done]\n";

const LIT: Color = Color { r: 0.9, g: 0.2, b: 0.5, a: 1.0 };

#[test]
fn hovering_an_edge_lights_it_instantly_and_leaving_drops_it() {
    fn view(_: &u32, _: &mut Cx<u32>) -> El {
        let paint = DiagramStyle::neutral(false);
        let s = scenes::built("stateDiagram-v2\n  Idle --> Busy : start", &paint, Some((Hover::Edges, LIT)), None).0.unwrap();
        col().w_full().child(crate::element::card(&s, &paint, false))
    }
    let mut rt = Runtime::new(0u32, view, (400.0, 400.0), Env::new(false, 1.0));
    rt.frame(0.0);
    let find = |rt: &Runtime<u32>, key: &str| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("no {key}"));
    let label_spot = find(&rt, "hover:e:Idle>Busy.t");
    let key = label_spot.key.clone().unwrap();
    let r = label_spot.rect;
    rt.pointer_move(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    rt.frame(1.0 / 60.0);
    assert_eq!(find(&rt, &key).hover, 1.0, "on in the first frame, like a node");
    assert_eq!(find(&rt, "hover:n:Idle").hover, 0.0);
    rt.pointer_move(1.0, 399.0);
    for _ in 0..12 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(find(&rt, &key).hover, 0.0, "and off as the pointer leaves");
}

#[test]
fn a_still_pointer_keeps_what_it_hovers_or_lets_go_as_a_streaming_diagram_moves() {
    #[allow(clippy::ptr_arg)] // The runtime's view takes its state type, which is a String here.
    fn view(s: &String, _: &mut Cx<String>) -> El {
        let paint = DiagramStyle::neutral(false);
        col().w_full().children(crate::render_streaming(s, &paint, Hover::Edges, LIT))
    }
    // What each hovered group lights, by the labels it shows lit.
    fn lit(rt: &Runtime<String>) -> Vec<Vec<String>> {
        let all = rt.elements();
        all.iter()
            .filter(|g| g.hover > 0.0 && g.key.is_some())
            .map(|g| {
                let inside = format!("{}/", g.path);
                let mut t: Vec<String> = all.iter().filter(|e| e.path.starts_with(&inside)).filter_map(|e| e.text.clone()).collect();
                t.sort();
                t
            })
            .collect()
    }
    let src = "graph TD\n  X -->|in| S\n  S --> W\n  W -->|out| Y\n";
    // The subgraph turns the placeholder node `S` into a frame around `D`: every node after it
    // shifts down an index, and the frame pushes `W` and `Y` down.
    let grown = format!("{src}  subgraph S\n    D\n  end\n");
    let rect = |rt: &Runtime<String>, key: &str| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key) && !e.exiting).map(|e| e.rect);
    // Over the label of an edge that stays, and over the node that goes.
    for (over, before) in [("hover:e:W>Y.t", vec!["out".to_owned()]), ("hover:n:S", vec!["in".to_owned()])] {
        let mut rt = Runtime::new(src.to_owned(), view, (600.0, 600.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let at = rect(&rt, over).unwrap_or_else(|| panic!("no {over}"));
        let y = rect(&rt, "n:Y").expect("Y");
        rt.pointer_move(at[0] + at[2] / 2.0, at[1] + at[3] / 2.0);
        rt.frame(1.0 / 60.0);
        let now = lit(&rt);
        assert!(!now.is_empty() && now.iter().all(|l| *l == before), "{over} lights {before:?}: {now:?}");
        rt.update(|s, _| *s = grown.clone());
        for _ in 0..240 {
            rt.frame(1.0 / 60.0);
            if !rt.elements().iter().any(|e| e.moving) {
                break;
            }
            for l in lit(&rt) {
                assert_eq!(l, before, "{over}: a still pointer keeps lighting what it was over, or lets go");
            }
        }
        let y2 = rect(&rt, "n:Y").expect("Y");
        assert!((y2[1] - y[1]).abs() > 8.0, "{over}: the diagram moved under the pointer: {y:?} → {y2:?}");
    }
}

fn find(rt: &Runtime<(String, bool)>, key: &str) -> Option<ElementInfo> {
    rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key))
}

fn view(s: &(String, bool), _: &mut Cx<(String, bool)>) -> El {
    let paint = DiagramStyle::neutral(true);
    let render = if s.1 { render_streaming } else { render_with_hover };
    col().w_full().children(render(&s.0, &paint, Hover::Edges, paint.text))
}

#[test]
fn a_finished_diagram_shows_whole_the_frame_it_mounts() {
    let mut rt = Runtime::new((String::new(), false), view, (600.0, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|s, _| s.0 = TWO.to_owned());
    rt.frame(0.0);
    // Everything but the hover groups, which stay unlit until hovered.
    let shown: Vec<ElementInfo> = rt.elements().into_iter().filter(|e| e.key.as_deref().is_none_or(|k| !k.starts_with("hover:") && k != "lit")).collect();
    assert!(find(&rt, "n:C").is_some() && find(&rt, "e:B>C").is_some());
    for e in shown.iter().filter(|e| !e.path.contains("/hover:")) {
        assert_eq!((e.opacity, e.scale), (1.0, 1.0), "{:?} fades or grows in", e.key);
    }
    // A rebuild that adds a node shows it whole too, and moves nothing that was there.
    let mut rt = Runtime::new((ONE.to_owned(), false), view, (600.0, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|s, _| s.0 = TWO.to_owned());
    rt.frame(0.0);
    assert_eq!(find(&rt, "n:C").unwrap().opacity, 1.0);
}

#[test]
fn a_streaming_diagram_brings_new_nodes_in_and_glides_the_rest() {
    let mut rt = Runtime::new((ONE.to_owned(), true), view, (600.0, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let a = find(&rt, "n:A").unwrap();
    rt.update(|s, _| s.0 = TWO.to_owned());
    rt.frame(1.0 / 60.0);
    let c = find(&rt, "n:C").unwrap();
    assert!(c.opacity < 0.5 && c.scale < 1.0, "a new node fades and grows in: {} {}", c.opacity, c.scale);
    assert_eq!(find(&rt, "n:A").unwrap().opacity, 1.0, "what's there stays");
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let (c, a2) = (find(&rt, "n:C").unwrap(), find(&rt, "n:A").unwrap());
    assert_eq!((c.opacity, c.scale), (1.0, 1.0));
    assert_eq!(a.path, a2.path, "the same element throughout");
}

#[test]
fn a_streaming_diagram_glides_inside_a_growth_row() {
    use rune::GrowthSpec;
    // A reply's row in a timeline snaps its contents' layout; the pieces still glide.
    #[allow(clippy::ptr_arg)] // The runtime's view takes its state type, which is a String here.
    fn view(s: &String, _: &mut Cx<String>) -> El {
        let paint = DiagramStyle::neutral(true);
        col().key("stack").w_full().growth(GrowthSpec::default())
            .child(col().key("row").w_full().children(render_streaming(s, &paint, Hover::Edges, paint.text)))
    }
    let find = |rt: &Runtime<String>, key: &str| rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap();
    let mut rt = Runtime::new(TWO.to_owned(), view, (600.0, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let before = find(&rt, "n:B").rect;
    rt.update(|s, _| s.push_str("  Z[First] --> A\n"));
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    let after = find(&rt, "n:B").rect;
    assert!((after[1] - before[1]).abs() > 10.0, "the new node moves B: {before:?} {after:?}");
    let mut rt = Runtime::new(TWO.to_owned(), view, (600.0, 600.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|s, _| s.push_str("  Z[First] --> A\n"));
    rt.frame(1.0 / 60.0);
    let mid = find(&rt, "n:B").rect;
    assert!((mid[1] - before[1]).abs() < (after[1] - before[1]).abs() - 1.0, "B glides, never jumps: {before:?} {mid:?} {after:?}");
}
