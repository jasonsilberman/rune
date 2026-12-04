use super::*;
use crate::el::{col, row, text};
use crate::{Cx, El, Env, TextStyle};
use std::cell::RefCell;
use std::rc::Rc;

struct S {
    rects: Rc<RefCell<Vec<[f32; 4]>>>,
    said: &'static str,
}

fn view(s: &S, cx: &mut Cx<S>) -> El {
    *s.rects.borrow_mut() = cx.selection_rects();
    col().size(600.0, 300.0).child(
        row().w_full().justify_end().child(
            col().max_w(480.0).py(8.0).px(12.0).fill(crate::Color::BLACK.alpha(0.05)).child(
                text(s.said).key("said").font(TextStyle::new(15.0, 400.0).lh(21.0)).wrap().selectable(true).selection_color(crate::Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }).spans(Vec::new()),
            ),
        ),
    )
}

fn bubble(rects: Rc<RefCell<Vec<[f32; 4]>>>, said: &'static str) -> Runtime<S> {
    let mut rt = Runtime::new(
        S { rects, said },
        view,
        (600.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt
}

#[test]
fn a_single_line_selection_stays_on_its_line_inside_a_padded_box() {
    let rects = Rc::new(RefCell::new(Vec::new()));
    let mut rt = bubble(Rc::clone(&rects), "what can you do for me?");
    let [x, y, w, h] = rt.presented("said").unwrap().0;
    rt.frame(0.1);
    rt.pointer_move(x + 4.0, y + h / 2.0);
    rt.pointer_down(x + 4.0, y + h / 2.0);
    rt.frame(0.2);
    rt.pointer_move(x + w - 10.0, y + h / 2.0);
    rt.frame(0.3);
    rt.pointer_up(x + w - 10.0, y + h / 2.0);
    rt.frame(0.4);
    rt.frame(0.5);
    assert!(!rects.borrow().is_empty(), "the drag selected something");
    let painted: Vec<[f32; 4]> = rt
        .instances
        .iter()
        .filter(|i| i.params[1] == crate::render::KIND_RECT && i.fill[0] > 0.5 && i.fill[1] < 0.1)
        .map(|i| i.rect)
        .collect();
    assert!(!painted.is_empty(), "the selection is painted");
    for r in painted {
        assert!(r[0] >= x - 0.5 && r[1] >= y - 0.5 && r[1] + r[3] <= y + h + 0.5, "highlight {r:?} stays on the text {:?}, not the box around it", [x, y, w, h]);
    }
}
