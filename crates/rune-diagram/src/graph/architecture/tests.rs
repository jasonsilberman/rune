use super::draw::tests::{Shape, shape};
use super::*;
use crate::tests::{assert_prefixes_never_panic, fonts};
use crate::{DiagramStyle, Scene, lay_out_growing};

fn architecture(src: &str) -> Architecture {
    match crate::parse(src).map(|p| p.diagram) {
        Some(crate::Diagram::Architecture(a)) => a,
        _ => panic!("not an architecture diagram: {src:?}"),
    }
}

fn scene(src: &str) -> Scene {
    crate::scene(src, &DiagramStyle::neutral(true), None).unwrap_or_else(|| panic!("draws: {src}"))
}

const EVERYTHING: &str = r#"architecture-beta
    title Shop "front"
    accTitle: The shop
    accDescr {
        service hidden(server)[Not a service]
    }
    group cloud(cloud)[Cloud]
    group api(logos:aws-lambda)["API [v2]"] in cloud
    service db(database)[Database] in api
    service web 'WWW'[Web] in cloud
    service cache(server)[Cache] in api %% hot
    service plain
    junction hub in cloud
    db:L -- R:cache
    cache:T --> B:hub
    hub:R <-[reads "all"]-> L:web
    web{group}:B-->T:plain
    plain:R <-- L:api
    this is nothing
    db:L -- R:nobody
    db:X -- R:web
    align row db cache"#;

#[test]
fn every_statement_reads() {
    let d = architecture(EVERYTHING);
    assert_eq!(d.title.as_deref(), Some("Shop \"front\""));
    let groups: Vec<_> = d.groups.iter().map(|g| (g.id.as_str(), g.title.as_str(), g.icon, g.parent)).collect();
    assert_eq!(groups, [("cloud", "Cloud", Some(Icon::Cloud), None), ("api", "API [v2]", Some(Icon::Function), Some(0))]);
    let ids: Vec<_> = d.nodes.iter().map(|n| (n.id.as_str(), n.group)).collect();
    assert_eq!(ids, [("db", Some(1)), ("web", Some(0)), ("cache", Some(1)), ("plain", None), ("hub", Some(0))]);
    assert!(matches!(&d.nodes[1].kind, NodeKind::Service { icon: None, badge: Some(b), title } if b == "WWW" && title == "Web"));
    assert!(matches!(d.nodes[4].kind, NodeKind::Junction));
    let links: Vec<_> = d.links.iter().map(|l| (l.ends.map(|e| (e.node, e.side, e.group)), l.arrows, l.label.as_deref())).collect();
    use Side::{Bottom, Left, Right, Top};
    assert_eq!(
        links,
        [
            ([(0, Left, None), (2, Right, None)], [false, false], None),
            ([(2, Top, None), (4, Bottom, None)], [false, true], None),
            ([(4, Right, None), (1, Left, None)], [true, true], Some("reads \"all\"")),
            ([(1, Bottom, Some(0)), (3, Top, None)], [false, true], None),
            ([(3, Right, None), (0, Left, Some(1))], [true, false], None),
        ],
        "an edge to nothing is skipped, and one to a group stops on its border"
    );
    assert!(d.aligns[0].row && d.aligns[0].members == [0, 2]);
}

#[test]
fn the_header_takes_a_statement_and_either_name() {
    assert_eq!(architecture("architecture service a(server)[A]").nodes.len(), 1);
    assert_eq!(architecture("architecture-beta\ngroup g(cloud)[Empty]").groups.len(), 1);
    assert!(crate::parse("architecture-beta\n  nothing here").is_none());
    assert!(crate::may_draw("architecture-beta\n") && crate::may_draw("architecture\n"));
}

#[test]
fn groups_nest_without_looping_and_only_so_deep() {
    let d = architecture("architecture-beta\ngroup a[A] in b\ngroup b[B] in a\ngroup c[C] in c\nservice s(disk)[S] in a");
    assert_eq!(d.around(d.nodes[0].group).count(), 2);
    let deep = |n: usize| format!("architecture-beta\ngroup g0[G]\n{}service s[S] in g{n}", (1..=n).map(|i| format!("group g{i}[G] in g{}\n", i - 1)).collect::<String>());
    assert!(crate::parse(&deep(MAX_DEPTH - 1)).is_some());
    assert!(crate::parse(&deep(MAX_DEPTH)).is_none());
}

#[test]
fn icons_go_by_the_last_word_that_means_something() {
    for (name, icon) in [
        ("database", Icon::Database),
        ("logos:aws-s3", Icon::Bucket),
        ("logos:aws-lambda", Icon::Function),
        ("mdi:account-group", Icon::User),
        ("aws:simple-queue-service", Icon::Queue),
        ("logos:Docker_Icon", Icon::Container),
        ("api", Icon::Gateway),
    ] {
        assert_eq!(Icon::named(name), Some(icon), "{name}");
    }
    assert_eq!(Icon::named("logos:nothing-known"), None);
    let drawn = |icon: &str| scene(&format!("architecture-beta\nservice a({icon})[A]")).pieces[0].ops.len();
    assert!(drawn("server") > drawn("unheard-of"));
}

/// The way from `a` to `b` in each drawing's own points.
fn gap(s: &Shape, a: usize, b: usize) -> [f32; 2] {
    [s.middles[b][0] - s.middles[a][0], s.middles[b][1] - s.middles[a][1]]
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// What must hold of any diagram, however its edges contradict each other.
fn assert_tidy(src: &str) -> (Architecture, Shape) {
    let d = architecture(src);
    let s = shape(&d);
    let apart = |a: [f32; 4], b: [f32; 4]| a[2] <= b[0] + 0.01 || b[2] <= a[0] + 0.01 || a[3] <= b[1] + 0.01 || b[3] <= a[1] + 0.01;
    let inside = |a: [f32; 4], b: [f32; 4]| a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3];
    for a in 0..d.nodes.len() {
        for b in 0..a {
            assert!(apart(s.bodies[a], s.bodies[b]) || !matches!(d.nodes[a].kind, NodeKind::Service { .. }) && s.middles[a] != s.middles[b], "{a} and {b} overlap in {src}");
        }
        for g in 0..d.groups.len() {
            if d.holds(g, a) {
                assert!(inside(s.bodies[a], s.frames[g]), "{a} sticks out of its group {g} in {src}");
            } else {
                assert!(apart(s.bodies[a], s.frames[g]), "{a} is in group {g}, which isn't its own, in {src}");
            }
        }
    }
    for a in 0..d.groups.len() {
        for b in 0..d.groups.len() {
            let nested = |a: usize, b: usize| d.around(Some(a)).any(|g| g == b);
            if nested(a, b) {
                assert!(inside(s.frames[a], s.frames[b]), "group {a} sticks out of {b} in {src}");
            } else if !nested(b, a) {
                assert!(apart(s.frames[a], s.frames[b]), "groups {a} and {b} overlap in {src}");
            }
        }
    }
    for (l, path) in d.links.iter().zip(&s.paths) {
        let ends = [(l.ends[0], path[0], path[1]), (l.ends[1], path[path.len() - 1], path[path.len() - 2])];
        for (e, at, next) in ends {
            let b = match (e.group, &d.nodes[e.node].kind) {
                (Some(g), _) => s.frames[g],
                (None, NodeKind::Service { .. }) => s.squares[e.node],
                _ => [s.middles[e.node][0], s.middles[e.node][1], s.middles[e.node][0], s.middles[e.node][1]],
            };
            let m = s.middles[e.node];
            let met = match e.side {
                Side::Left => near(at[0], b[0]) && near(at[1], m[1]),
                Side::Right => near(at[0], b[2]) && near(at[1], m[1]),
                Side::Top => near(at[0], m[0]) && near(at[1], b[1]),
                // Under the title, when there is one.
                Side::Bottom => near(at[0], m[0]) && at[1] >= b[3] - 0.01 && at[1] <= s.bodies[e.node][3].max(b[3]) + 4.01,
            };
            assert!(met, "an edge meets {:?} of {} at {at:?}, not {b:?}, in {src}", e.side, e.node);
            let u = e.side.dir().map(|v| v as f32);
            let (dx, dy) = (next[0] - at[0], next[1] - at[1]);
            assert!(dx * u[0] + dy * u[1] > 0.0 && near(dx * u[1], 0.0) && near(dy * u[0], 0.0), "an edge leaves {:?} straight out in {src}: {path:?}", e.side);
        }
        for w in path.windows(2) {
            assert!(near(w[0][0], w[1][0]) || near(w[0][1], w[1][1]), "an edge slants in {src}: {path:?}");
            let line = [w[0][0].min(w[1][0]), w[0][1].min(w[1][1]), w[0][0].max(w[1][0]), w[0][1].max(w[1][1])];
            for (n, (body, square)) in s.bodies.iter().zip(&s.squares).enumerate() {
                let title = [body[0], square[3], body[2], body[3]];
                let service = matches!(d.nodes[n].kind, NodeKind::Service { .. });
                assert!(!service || apart(line, *square) && apart(line, title), "an edge runs over {n} in {src}: {path:?} over {body:?}");
            }
        }
    }
    (d, s)
}

/// Small numbers that look random and are the same every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }
}

#[test]
fn any_diagram_is_tidy() {
    for seed in 0..150 {
        let mut dice = Dice(seed);
        let (groups, nodes) = (dice.roll(5), 1 + dice.roll(12));
        let mut src = String::from("architecture-beta\n");
        for g in 0..groups {
            let parent = if g > 0 && dice.roll(2) == 0 { format!(" in g{}", dice.roll(g)) } else { String::new() };
            src += &format!("group g{g}(cloud)[{}]{parent}\n", ["", "Group", "A group with quite a long title"][dice.roll(3)]);
        }
        for n in 0..nodes {
            let parent = if groups > 0 && dice.roll(3) > 0 { format!(" in g{}", dice.roll(groups)) } else { String::new() };
            if dice.roll(5) == 0 {
                src += &format!("junction n{n}{parent}\n");
            } else {
                src += &format!("service n{n}(server)[{}]{parent}\n", ["", "One", "A much longer name that wraps over lines"][dice.roll(3)]);
            }
        }
        for _ in 0..dice.roll(2 * nodes + 1) {
            let mut end = || (dice.roll(nodes), ["L", "R", "T", "B"][dice.roll(4)], ["", "", "{group}"][dice.roll(3)]);
            let ((a, s, g), (b, t, h)) = (end(), end());
            src += &format!("n{a}{g}:{s} {} {t}:n{b}{h}\n", ["--", "-->", "<-[a label]->"][dice.roll(3)]);
        }
        assert_tidy(&src);
    }
}

/// Edges between neighbours on a grid name sides that can all be kept, so all are.
#[test]
fn sides_that_agree_are_all_kept() {
    for seed in 0..60 {
        let mut dice = Dice(seed);
        let (w, h) = (2 + dice.roll(3), 1 + dice.roll(4));
        let mut src = String::from("architecture-beta\n");
        let mut names: Vec<usize> = (0..w * h).collect();
        for i in (1..names.len()).rev() {
            names.swap(i, dice.roll(i + 1));
        }
        for n in 0..w * h {
            src += &format!("service n{n}(disk)[N{n}]\n");
        }
        let mut joined = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let me = names[y * w + x];
                if x + 1 < w {
                    joined.push((me, names[y * w + x + 1], "R", "L"));
                }
                if y + 1 < h {
                    joined.push((me, names[(y + 1) * w + x], "B", "T"));
                }
            }
        }
        for &(a, b, s, t) in &joined {
            src += &if dice.roll(2) == 0 { format!("n{a}:{s} -- {t}:n{b}\n") } else { format!("n{b}:{t} -- {s}:n{a}\n") };
        }
        let (_, s) = assert_tidy(&src);
        for (a, b, side, _) in joined {
            let [x, y] = gap(&s, a, b);
            assert!(if side == "R" { x > 0.0 && near(y, 0.0) } else { y > 0.0 && near(x, 0.0) }, "n{b} is off n{a}'s {side} in {src}");
        }
        assert!(s.paths.iter().all(|p| p.len() == 2), "neighbours join in a straight line");
    }
}

#[test]
fn a_corner_edge_bends_once() {
    for (a, b, way) in [("R", "T", [1.0, 1.0]), ("R", "B", [1.0, -1.0]), ("L", "T", [-1.0, 1.0]), ("L", "B", [-1.0, -1.0]), ("T", "L", [1.0, -1.0]), ("B", "R", [-1.0, 1.0])] {
        let (_, s) = assert_tidy(&format!("architecture-beta\nservice a(disk)[A]\nservice b(disk)[B]\nservice c(disk)[C]\na:{a} --> {b}:b\na:{a} -- {}:c", match a { "R" => "L", "L" => "R", "T" => "B", _ => "T" }));
        let [x, y] = gap(&s, 0, 1);
        assert!(x * way[0] > 0.0 && y * way[1] > 0.0, "{a} to {b} goes {x}, {y}");
        assert_eq!(s.paths.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2], "one bend, and a straight line past it");
    }
}

#[test]
fn fans_stay_in_order_with_the_middle_straight() {
    for (side, facing, axis) in [("R", "L", 1), ("B", "T", 0)] {
        let sources: String = (0..5).map(|i| format!("service s{i}(disk)[S{i}]\n")).collect();
        let edges: String = (0..5).map(|i| format!("s{i}:{side} --> {facing}:hub\n")).collect();
        let (_, s) = assert_tidy(&format!("architecture-beta\n{sources}service hub(server)[Hub]\n{edges}"));
        assert!((0..4).all(|i| s.middles[i][axis] < s.middles[i + 1][axis]));
        assert!(near(s.middles[2][axis], s.middles[5][axis]));
    }
}

#[test]
fn loose_parts_sit_side_by_side() {
    let (_, s) = assert_tidy("architecture-beta\nservice a(disk)[A]\nservice b(disk)[B]\nservice c(disk)[C]\nservice d(disk)[D]\na:R -- L:b\nc:R -- L:d");
    assert!(s.middles.windows(2).all(|w| w[0][0] < w[1][0] && near(w[0][1], w[1][1])));
}

#[test]
fn aligned_services_share_a_line_in_order() {
    let (_, s) = assert_tidy("architecture-beta\nservice a(disk)[A]\nservice b(disk)[B]\nservice c(disk)[C]\nalign row b a c\nalign column a c");
    assert!(s.middles[1][0] < s.middles[0][0] && near(s.middles[1][1], s.middles[0][1]));
    let (_, s) = assert_tidy("architecture-beta\nservice a(disk)[A]\nservice b(disk)[B]\nservice c(disk)[C]\nalign column c a b");
    assert!(s.middles[2][1] < s.middles[0][1] && s.middles[0][1] < s.middles[1][1] && near(s.middles[0][0], s.middles[1][0]));
}

const JUNCTIONS: &str = "architecture-beta\nservice left(disk)[Disk]\nservice top(disk)[Disk]\nservice bottom(disk)[Disk]\nservice gate(internet)[Gateway]\njunction hub\nleft:R -- L:hub\ntop:B -- T:hub\nbottom:T -- B:hub\nhub:R --> L:gate";

#[test]
fn lines_meet_at_a_junction_that_draws_nothing() {
    let (_, s) = assert_tidy(JUNCTIONS);
    assert!(s.paths.iter().all(|p| p.contains(&s.middles[4]) && p.len() == 2));
    let drawn = scene(JUNCTIONS);
    assert!(drawn.pieces.iter().all(|p| p.key != "n:hub"));
    assert_eq!(drawn.pieces.iter().filter(|p| p.key.starts_with("e:")).count(), 4);
}

#[test]
fn an_edge_off_a_junctions_group_reaches_the_junction() {
    let src = "architecture-beta\ngroup g(cloud)[G]\njunction j in g\nservice s(disk)[S] in g\nservice t(disk)[T]\ns:R -- L:j\nj{group}:R --> L:t";
    let ops = |src: &str| scene(src).pieces.into_iter().find(|p| p.key == "e:j>t").expect("the edge draws").ops.len();
    assert_eq!(ops(src), ops(&src.replace("{group}", "")) + 1);
}

#[test]
fn edges_that_end_apart_never_share_a_line_in_a_gap() {
    let (d, s) = assert_tidy(
        "architecture-beta\nservice a(disk)[A]\nservice b(disk)[B]\nservice c(disk)[C]\nservice d(disk)[D]\nalign column a b\nalign column c d\nalign row a c\nalign row b d\na:R --> L:d\nb:R --> L:c",
    );
    assert!(!super::route::together(&d, 0, 1));
    let upright = |p: &[[f32; 2]]| p.windows(2).find(|w| near(w[0][0], w[1][0])).map(|w| w[0][0]).expect("each crosses to the other row");
    assert!((upright(&s.paths[0]) - upright(&s.paths[1])).abs() > 5.0);
}

#[test]
fn labels_clear_the_services_beside_them() {
    let src = "architecture-beta\nservice a(disk)[A]\nservice b(disk)[B]\nservice c(disk)[C]\na:R -[quite a long label here]-> L:b\na:B -[another long label]-> T:c\na:R -[twice]-> L:b";
    let drawn = scene(src);
    let boxes: Vec<[f32; 4]> = drawn.labels.iter().map(|l| [l.at[0], l.at[1], l.at[0] + l.size[0], l.at[1] + l.size[1]]).chain(drawn.pieces.iter().filter(|p| p.key.starts_with("n:")).map(|p| [p.at[0], p.at[1], p.at[0] + p.size[0], p.at[1] + p.size[1]])).collect();
    assert_eq!(boxes.len(), 9);
    for (i, a) in boxes.iter().enumerate() {
        for b in &boxes[..i] {
            assert!(a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1], "{a:?} covers {b:?}");
        }
    }
}

#[test]
fn every_prefix_draws_or_declines() {
    for (i, src) in [EVERYTHING, JUNCTIONS].into_iter().enumerate() {
        assert_prefixes_never_panic(src, i == 0);
    }
}

#[test]
fn a_streaming_diagram_keeps_each_key_and_never_shrinks() {
    let paint = DiagramStyle::neutral(false);
    let (mut held, mut keys, mut size) = (None, Vec::<String>::new(), [0.0f32; 2]);
    for (end, _) in JUNCTIONS.match_indices('\n').chain([(JUNCTIONS.len(), "")]).skip(1) {
        let (scene, memory) = lay_out_growing(&JUNCTIONS[..end], &paint, None, held, fonts());
        let scene = scene.unwrap_or_else(|e| panic!("{e}"));
        let now: Vec<String> = scene.pieces.iter().map(|p| p.key.clone()).collect();
        assert!(keys.iter().all(|k| now.contains(k)), "{keys:?} then {now:?}");
        assert!(scene.size[0] >= size[0] && scene.size[1] >= size[1]);
        (keys, size) = (now, scene.size);
        held = Some(std::sync::Arc::new(memory));
    }
    assert!(["n:left", "n:gate", "e:left>hub", "e:hub>gate"].iter().all(|k| keys.iter().any(|n| n == k)), "{keys:?}");
}

/// A long tangle of edges, as big as the cap lets through, lays out in bounded time.
#[test]
fn the_biggest_diagrams_draw_in_bounded_time() {
    let paint = DiagramStyle::neutral(true).max_items(crate::MAX_ITEMS_CEILING);
    let sides = [("R", "L"), ("B", "T"), ("R", "T"), ("L", "B"), ("T", "T")];
    let tangle = |nodes: usize, edges: usize, step: usize| {
        let mut src = String::from("architecture-beta\n");
        (0..nodes).for_each(|n| src += &format!("service n{n}(server)[N{n}]\n"));
        (0..edges).for_each(|e| {
            let (s, t) = sides[e % sides.len()];
            src += &format!("n{}:{s} --> {t}:n{}\n", e % nodes, (e * step + 1) % nodes);
        });
        src
    };
    let hub: String = std::iter::once("architecture-beta\nservice hub(server)[Hub]\n".to_owned()).chain((0..700).map(|n| format!("service n{n}(disk)[N]\nn{n}:R --> L:hub\n"))).collect();
    for src in [tangle(700, 700, 1), tangle(500, 900, 7), hub] {
        let t = rune::time::now();
        assert!(crate::scene(&src, &paint, None).is_some());
        assert!(t.elapsed().as_secs_f32() < 10.0, "{:?}", t.elapsed());
    }
}
