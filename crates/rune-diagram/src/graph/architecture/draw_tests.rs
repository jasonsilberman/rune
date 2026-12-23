//! Where everything in a diagram stands, for its tests to measure.

use super::*;

pub(in super::super) struct Shape {
    pub middles: Vec<[f32; 2]>,
    /// Each service's square, and that with its title.
    pub squares: Vec<[f32; 4]>,
    pub bodies: Vec<[f32; 4]>,
    pub frames: Vec<[f32; 4]>,
    pub paths: Vec<Vec<[f32; 2]>>,
}

pub(in super::super) fn shape(d: &Architecture) -> Shape {
    let paint = DiagramStyle::neutral(true);
    crate::text::measuring(crate::tests::fonts(), || {
        let l = Layout::new(d, &labels(d, &paint), &paint);
        let middles: Vec<[f32; 2]> = (0..d.nodes.len()).map(|n| l.middle(n)).collect();
        let around = |n: usize, [side, up, down]: [f32; 3]| [middles[n][0] - side, middles[n][1] - up, middles[n][0] + side, middles[n][1] + down];
        Shape {
            squares: (0..d.nodes.len()).map(|n| around(n, [l.bodies[n].tile / 2.0, TILE / 2.0, TILE / 2.0])).collect(),
            bodies: (0..d.nodes.len()).map(|n| around(n, l.bodies[n].reach(&d.nodes[n].kind))).collect(),
            paths: (0..d.links.len()).map(|i| l.path(i)).collect(),
            frames: l.frames.clone(),
            middles,
        }
    })
}
