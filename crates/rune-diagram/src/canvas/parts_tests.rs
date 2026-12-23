use crate::{DiagramStyle, Hover, scene};

fn keys(src: &str) -> Vec<String> {
    let s = scene(src, &DiagramStyle::neutral(true), Some((Hover::Edges, DiagramStyle::neutral(true).text))).expect("draws");
    s.pieces.iter().map(|p| p.key.clone()).chain(s.label_keys.iter().map(|k| k.0.clone())).collect()
}

fn has(keys: &[String], want: &[&str]) -> bool {
    want.iter().all(|w| keys.iter().any(|k| k == w))
}

#[test]
fn flowchart_pieces_are_keyed_by_mermaid_id_across_rebuilds() {
    let a = keys("graph TD\n  A[Start] --> B{Ok?}\n");
    assert!(has(&a, &["n:A", "n:B", "e:A>B", "n:A.t0", "n:B.t0"]), "{a:?}");
    // A line arriving adds its own pieces and keeps every key it had.
    let b = keys("graph TD\n  A[Start] --> B{Ok?}\n  B -->|yes| C[Done]\n  B --> C\n");
    assert!(a.iter().all(|k| b.contains(k)), "{a:?} → {b:?}");
    assert!(has(&b, &["n:C", "e:B>C", "e:B>C~1", "e:B>C.t0"]), "{b:?}");
    // A subgraph is a frame by its id; nodes inside it keep their ids when it arrives around them.
    let c = keys("graph TD\n  subgraph core [Core]\n    A --> B\n  end\n  B --> C\n");
    assert!(has(&c, &["g:core", "g:core.t0", "n:A", "n:B", "n:C", "e:A>B", "e:B>C"]), "{c:?}");
}

#[test]
fn sequence_and_state_pieces_keep_their_keys_as_lines_arrive() {
    let a = keys("sequenceDiagram\n  participant A\n  participant B\n  A->>B: hi\n");
    assert!(has(&a, &["n:p0", "n:p1", "n:p0.end", "g:life0", "e:m0", "e:m0.t0"]), "{a:?}");
    let b = keys("sequenceDiagram\n  participant A\n  participant B\n  A->>B: hi\n  B-->>A: hello\n  Note over A,B: done\n");
    assert!(a.iter().all(|k| b.contains(k)), "{a:?} → {b:?}");
    assert!(has(&b, &["e:m1", "n:note2"]), "{b:?}");

    let s = keys("stateDiagram-v2\n  [*] --> Idle\n  Idle --> Busy : go\n");
    assert!(has(&s, &["n:Idle", "n:Busy", "e:Idle>Busy", "e:Idle>Busy.t0"]), "{s:?}");
}
