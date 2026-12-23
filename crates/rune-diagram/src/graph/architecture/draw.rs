//! An architecture diagram's grid sized to what stands in it, and drawn.

use std::collections::HashMap;

use rune_core::{Color, TextStyle};

use super::grid::{Cells, place};
use super::icons::Icon;
use super::route::{Point, Routes, route};
use super::{Architecture, End, NodeKind, Side};
use crate::canvas::parts::{Kind, Names, Part};
use crate::canvas::{Canvas, Measured, Scene, dist, group_border, lerp, measure_wrap, over_color, rounded_rect, unit};
use crate::chart::{bold, small};
use crate::layout::connector::{connector, inset, label_box, outside, title_box};
use crate::layout::draw::{Edge, Head, Line, title_x};
use crate::{Align, DiagramStyle, EdgeStyle, Hover};

/// A service's square, and the icon in it.
const TILE: f32 = 52.0;
const GLYPH: f32 = 26.0;
/// Between a service's square and its title, and its title and an edge under it.
const TITLE_GAP: f32 = 6.0;
const FOOT: f32 = 4.0;
/// Titles wrap past this, so a column stays narrow.
const TITLE_WRAP: f32 = 124.0;
/// The least between two columns and between two rows, outside any group's border.
const GAPS: [f32; 2] = [44.0, 40.0];
/// Between edges side by side in one gap, and from the outermost to what the gap is between.
const LANE: f32 = 10.0;
const LANE_EDGE: f32 = 20.0;
/// Around what a group holds, and around its title.
const PAD: f32 = 16.0;
const HEAD: [f32; 2] = [12.0, 7.0];
const HEAD_FOOT: f32 = 9.0;
const HEAD_GLYPH: f32 = 15.0;
const HEAD_GAP: f32 = 6.0;
/// How round an edge's bend is.
const BEND: f32 = 6.0;

/// One axis of the grid: where each column (or row) and each gap before it starts and ends.
struct Axis {
    cells: Vec<[f32; 2]>,
    /// Where a service's middle is in each.
    middles: Vec<f32>,
    gaps: Vec<[f32; 2]>,
}

/// What each column (or row) needs either side of its middle, and what stands in the gaps.
struct Tracks {
    extents: Vec<[f32; 2]>,
    /// The room groups' borders and titles take before and after each cell.
    pads: Vec<[f32; 2]>,
    gaps: Vec<f32>,
}

impl Tracks {
    fn axis(&self) -> Axis {
        let (mut at, mut out) = (0.0, Axis { cells: Vec::new(), middles: Vec::new(), gaps: Vec::new() });
        for (i, gap) in self.gaps.iter().enumerate() {
            at += i.checked_sub(1).map_or(0.0, |i| self.pads[i][1]);
            out.gaps.push([at, at + gap]);
            at += gap;
            if let (Some(pad), Some(e)) = (self.pads.get(i), self.extents.get(i)) {
                at += pad[0];
                out.cells.push([at, at + e[0] + e[1]]);
                out.middles.push(at + e[0]);
                at += e[0] + e[1];
            }
        }
        out
    }
}

struct Body {
    /// Its square's width; none for a junction.
    tile: f32,
    title: Measured,
    badge: Option<Measured>,
}

impl Body {
    /// How far it reaches from its middle: to the sides, up and down.
    fn reach(&self, kind: &NodeKind) -> [f32; 3] {
        match kind {
            NodeKind::Service { .. } => [self.tile.max(self.title.size[0]) / 2.0, TILE / 2.0, self.foot()],
            NodeKind::Junction => [0.0, 0.0, 0.0],
            NodeKind::Empty => [TILE / 2.0, 8.0, 8.0],
        }
    }

    fn foot(&self) -> f32 {
        TILE / 2.0 + if self.title.text.is_empty() { 0.0 } else { TITLE_GAP + self.title.size[1] }
    }
}

struct Layout<'a> {
    d: &'a Architecture,
    cells: Cells,
    routes: Routes,
    bodies: Vec<Body>,
    heads: Vec<Measured>,
    /// How far each group's border sits outside the cells it spans: left, top, right, bottom.
    pads: Vec<[f32; 4]>,
    axes: [Axis; 2],
    frames: Vec<[f32; 4]>,
    /// Where each edge's label sits: a stretch of its path, and the gap that crosses.
    spots: Vec<Option<Spot>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Spot {
    /// Whether the stretch runs across, along the row track `track`, or down a column track.
    across: bool,
    track: i32,
    gap: usize,
}

fn edge_font(paint: &DiagramStyle) -> TextStyle {
    small(paint)
}

fn head_font(paint: &DiagramStyle) -> TextStyle {
    bold(small(paint))
}

/// How wide a group's title is with its icon.
fn head_width(icon: Option<Icon>, title: &Measured) -> f32 {
    let glyph = if icon.is_some() { HEAD_GLYPH } else { 0.0 };
    glyph + title.size[0] + if icon.is_some() && !title.text.is_empty() { HEAD_GAP } else { 0.0 }
}

fn labels(d: &Architecture, paint: &DiagramStyle) -> Vec<Option<Measured>> {
    d.links.iter().map(|l| l.label.as_ref().map(|t| measure_wrap(t, edge_font(paint), 160.0))).collect()
}

pub(crate) fn draw(d: &Architecture, paint: &DiagramStyle, hover: Option<(Hover, Color)>) -> Option<Scene> {
    let labels = labels(d, paint);
    let l = Layout::new(d, &labels, paint);
    let head = |arrow: bool| if arrow { Head::Arrow } else { Head::None };
    let edges: Vec<Edge> = d
        .links
        .iter()
        .map(|l| Edge {
            from: l.ends[0].node,
            to: l.ends[1].node,
            label: None,
            line: Line::Solid,
            start: head(l.arrows[0]),
            end: head(l.arrows[1]),
            minlen: 1,
            style: EdgeStyle::default(),
            on_cluster: [None; 2],
        })
        .collect();
    let names = Names::new(d.nodes.iter().map(|n| n.id.clone()).collect(), &edges, d.groups.iter().map(|g| g.id.clone()).collect());
    let mut c = Canvas { hover, names, ..Canvas::default() };
    let titles = l.groups(&mut c, paint);
    l.edges(&mut c, &edges, &labels, &titles, paint);
    l.services(&mut c, paint);
    c.part(None);
    c.finish_fit(paint)
}

impl<'a> Layout<'a> {
    fn new(d: &'a Architecture, labels: &[Option<Measured>], paint: &DiagramStyle) -> Self {
        let cells = place(d);
        let routes = route(d, &cells);
        let bodies: Vec<Body> = d
            .nodes
            .iter()
            .map(|n| match &n.kind {
                NodeKind::Service { badge, title, .. } => {
                    let badge = badge.as_ref().map(|b| measure_wrap(b, head_font(paint), TITLE_WRAP));
                    let tile = badge.as_ref().map_or(TILE, |b| TILE.max(b.size[0] + 16.0));
                    Body { tile, title: measure_wrap(title, paint.font, TITLE_WRAP), badge }
                }
                NodeKind::Junction | NodeKind::Empty => Body { tile: 0.0, title: Measured::default(), badge: None },
            })
            .collect();
        let heads: Vec<Measured> = d.groups.iter().map(|g| measure_wrap(&g.title, head_font(paint), 240.0)).collect();
        let pads = pads(d, &cells, &heads);
        let spots = spots(&cells, &routes.paths, labels);
        let empty = || Axis { cells: Vec::new(), middles: Vec::new(), gaps: Vec::new() };
        let mut l = Layout { d, cells, routes, bodies, heads, pads, axes: [empty(), empty()], frames: Vec::new(), spots };
        l.size(labels);
        l.frames = l.frame();
        l
    }

    /// Sizes the columns, the rows and the gaps between them to what they hold.
    fn size(&mut self, labels: &[Option<Measured>]) {
        let mut tracks = [0, 1].map(|a| {
            let n = self.cells.size[a];
            let gaps = (0..=n).map(|g| {
                let lanes = self.routes.counts[a][g];
                let run = lanes.saturating_sub(1) as f32 * LANE;
                let outer = g == 0 || g == n;
                if !outer { GAPS[a].max(run + 2.0 * LANE_EDGE) } else if lanes > 0 { run + LANE_EDGE } else { 0.0 }
            });
            Tracks { extents: vec![[0.0; 2]; n], pads: vec![[0.0; 2]; n], gaps: gaps.collect() }
        });
        for ((n, node), b) in self.d.nodes.iter().enumerate().zip(&self.bodies) {
            let [side, up, down] = b.reach(&node.kind);
            let cell = self.cells.nodes[n];
            for (t, at, need) in [(0, cell[0], [side, side]), (1, cell[1], [up, down])] {
                let e = &mut tracks[t].extents[at as usize];
                *e = [e[0].max(need[0]), e[1].max(need[1])];
            }
        }
        for (g, b) in self.cells.groups.iter().enumerate() {
            for a in 0..2 {
                let (first, last) = (b[a] as usize, b[a + 2] as usize);
                tracks[a].pads[first][0] = tracks[a].pads[first][0].max(self.pads[g][a]);
                tracks[a].pads[last][1] = tracks[a].pads[last][1].max(self.pads[g][a + 2]);
            }
        }
        for (spot, m) in self.spots.iter().zip(labels) {
            let (Some(s), Some(m)) = (spot, m) else { continue };
            let [w, h] = label_box(m);
            if s.across {
                tracks[0].gaps[s.gap] = tracks[0].gaps[s.gap].max(w + 28.0);
            } else {
                tracks[1].gaps[s.gap] = tracks[1].gaps[s.gap].max(h + 28.0);
                let i = s.track as usize / 2;
                if s.track % 2 == 0 {
                    let run = self.routes.counts[0][i].saturating_sub(1) as f32 * LANE;
                    tracks[0].gaps[i] = tracks[0].gaps[i].max(w + run + 8.0);
                } else {
                    tracks[0].extents[i] = tracks[0].extents[i].map(|e| e.max(w / 2.0));
                }
            }
        }
        for g in self.inner_first() {
            let need = head_width(self.d.groups[g].icon, &self.heads[g]) + 2.0 * HEAD[0];
            let [l, _, r, _] = self.outer(g, &[tracks[0].axis(), tracks[1].axis()]);
            let (first, last) = (self.cells.groups[g][0] as usize, self.cells.groups[g][2] as usize);
            let more = (need - (r - l)).max(0.0) / (last + 1 - first) as f32 / 2.0;
            for e in &mut tracks[0].extents[first..=last] {
                *e = e.map(|v| v + more);
            }
        }
        self.axes = tracks.map(|t| t.axis());
    }

    fn inner_first(&self) -> Vec<usize> {
        inner_first(self.d)
    }

    /// The most room group `g` has: the cells it spans and its own border's room around them.
    fn outer(&self, g: usize, axes: &[Axis; 2]) -> [f32; 4] {
        let (b, p) = (self.cells.groups[g], self.pads[g]);
        [
            axes[0].cells[b[0] as usize][0] - p[0],
            axes[1].cells[b[1] as usize][0] - p[1],
            axes[0].cells[b[2] as usize][1] + p[2],
            axes[1].cells[b[3] as usize][1] + p[3],
        ]
    }

    /// Each group's border: close around what it holds, and wide enough for its title.
    fn frame(&self) -> Vec<[f32; 4]> {
        let mut held = vec![[f32::MAX, f32::MAX, f32::MIN, f32::MIN]; self.d.groups.len()];
        let grow = |b: &mut [f32; 4], c: [f32; 4]| *b = [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[2]), b[3].max(c[3])];
        for (n, node) in self.d.nodes.iter().enumerate() {
            if let Some(g) = node.group {
                let ([x, y], [side, up, down]) = (self.middle(n), self.bodies[n].reach(&node.kind));
                grow(&mut held[g], [x - side, y - up, x + side, y + down]);
            }
        }
        let mut out = vec![[0.0; 4]; self.d.groups.len()];
        for g in self.inner_first() {
            let room = self.outer(g, &self.axes);
            let top = self.head_height(g);
            let b = held[g];
            let need = head_width(self.d.groups[g].icon, &self.heads[g]) + 2.0 * HEAD[0];
            let more = (need - (b[2] - b[0] + 2.0 * PAD)).max(0.0) / 2.0;
            let mut f = [b[0] - PAD - more, b[1] - top, b[2] + PAD + more, b[3] + PAD];
            // Not past its room: what doesn't fit on one side goes to the other.
            if f[0] < room[0] {
                f = [room[0], f[1], (f[2] + room[0] - f[0]).min(room[2]), f[3]];
            } else if f[2] > room[2] {
                f = [(f[0] + room[2] - f[2]).max(room[0]), f[1], room[2], f[3]];
            }
            out[g] = f;
            if let Some(p) = self.d.groups[g].parent {
                grow(&mut held[p], f);
            }
        }
        out
    }

    fn head_height(&self, g: usize) -> f32 {
        head_height(self.d.groups[g].icon, &self.heads[g])
    }

    fn middle(&self, n: usize) -> [f32; 2] {
        let c = self.cells.nodes[n];
        [self.axes[0].middles[c[0] as usize], self.axes[1].middles[c[1] as usize]]
    }

    /// Where an edge meets `e`: the middle of the side it names, under the title at the bottom.
    fn port(&self, e: End) -> [f32; 2] {
        let at = self.middle(e.node);
        if let Some(g) = e.group {
            let f = self.frames[g];
            return match e.side {
                Side::Left => [f[0], at[1]],
                Side::Right => [f[2], at[1]],
                Side::Top => [at[0], f[1]],
                Side::Bottom => [at[0], f[3]],
            };
        }
        if !matches!(self.d.nodes[e.node].kind, NodeKind::Service { .. }) {
            return at;
        }
        let b = &self.bodies[e.node];
        let u = e.side.dir().map(|v| v as f32);
        let down = if e.side == Side::Bottom && !b.title.text.is_empty() { b.foot() + FOOT } else { TILE / 2.0 };
        [at[0] + u[0] * b.tile / 2.0, at[1] + u[1] * down]
    }

    /// The line from a junction to its group's border, where an edge off that border would
    /// otherwise leave the lines that meet there hanging.
    fn stub(&self, e: End) -> Option<Vec<[f32; 2]>> {
        e.group?;
        let (at, u) = (self.cells.nodes[e.node], e.side.dir());
        let ahead = |c: &[i32; 2]| {
            let d = [c[0] - at[0], c[1] - at[1]];
            d[0] * u[0] + d[1] * u[1] > 0 && d[0] * u[1] == 0 && d[1] * u[0] == 0
        };
        let holds = |n: usize| e.group.is_some_and(|g| self.d.holds(g, n));
        let clear = !self.cells.nodes.iter().enumerate().any(|(n, c)| holds(n) && ahead(c));
        (clear && matches!(self.d.nodes[e.node].kind, NodeKind::Junction)).then(|| vec![self.middle(e.node), self.port(e)])
    }

    /// Where track `t` of an axis runs, in lane `lane` when it is a gap.
    fn track(&self, axis: usize, t: i32, lane: Option<usize>) -> f32 {
        let i = t as usize / 2;
        if t % 2 != 0 {
            return self.axes[axis].middles[i];
        }
        let [a, b] = self.axes[axis].gaps[i];
        let last = self.routes.counts[axis][i].saturating_sub(1) as f32;
        let off = lane.map_or(0.0, |l| (l as f32 - last / 2.0) * LANE);
        // Lanes outside the whole grid keep their distance from it.
        let mid = if i == 0 { b - LANE_EDGE - last * LANE / 2.0 } else if i + 1 == self.axes[axis].gaps.len() { a + LANE_EDGE + last * LANE / 2.0 } else { (a + b) / 2.0 };
        mid + off
    }

    /// Edge `i`'s corners, from one side it names to the other.
    fn path(&self, i: usize) -> Vec<[f32; 2]> {
        let path = &self.routes.paths[i];
        let last = path.len() - 1;
        let lane = |j: Option<usize>, axis: usize| {
            let j = j.filter(|&j| j < last && path[j][axis] == path[j + 1][axis])?;
            self.routes.lanes.get(&(i, j)).copied()
        };
        let mut out: Vec<[f32; 2]> = path
            .iter()
            .enumerate()
            .map(|(j, p)| [0, 1].map(|axis| self.track(axis, p[axis], lane(j.checked_sub(1), axis).or_else(|| lane(Some(j), axis)))))
            .collect();
        let ends = self.d.links[i].ends;
        out[0] = self.port(ends[0]);
        out[last] = self.port(ends[1]);
        out
    }

    /// Where the middle of an edge's label goes, on `path`.
    fn label_at(&self, spot: Spot, link: usize, path: &[[f32; 2]]) -> [f32; 2] {
        let [a, b] = self.axes[usize::from(!spot.across)].gaps[spot.gap];
        let mid = (a + b) / 2.0;
        let tracks = &self.routes.paths[link];
        let j = (0..tracks.len() - 1).find(|&j| crosses(tracks[j], tracks[j + 1], spot)).unwrap_or(0);
        if spot.across { [mid, path[j][1]] } else { [path[j][0], mid] }
    }

    fn groups(&self, c: &mut Canvas, paint: &DiagramStyle) -> Vec<[f32; 4]> {
        let ink = paint.text.alpha(paint.text.a * 0.74);
        let paths: Vec<Vec<[f32; 2]>> = (0..self.d.links.len()).map(|i| self.path(i)).collect();
        let mut titles = Vec::new();
        let mut order = self.inner_first();
        order.reverse();
        for g in order {
            let (f, group, title) = (self.frames[g], &self.d.groups[g], &self.heads[g]);
            c.part(Some(Part::Index(Kind::Frame, g)));
            c.shape(rounded_rect(f[0], f[1], f[2], f[3], 6.0), paint.cluster_fill, group_border(paint), 1.0);
            let width = head_width(group.icon, title);
            if width <= 0.0 {
                continue;
            }
            let height = title.size[1].max(HEAD_GLYPH);
            let band = f[1] + HEAD[1] + height / 2.0;
            let mut through: Vec<f32> = paths
                .iter()
                .flat_map(|p| p.windows(2))
                .filter(|w| (w[0][1] - w[1][1]).abs() > 1e-3 && (w[0][1].min(w[1][1])..=w[0][1].max(w[1][1])).contains(&band) && (f[0]..=f[2]).contains(&w[0][0]))
                .map(|w| w[0][0])
                .collect();
            through.sort_by(f32::total_cmp);
            let mut x = title_x(f[0], f[2], width, &through);
            let all = Measured { size: [width, height], ..Measured::default() };
            titles.push(title_box(&all, [x, f[1] + HEAD[1]]));
            if let Some(icon) = group.icon {
                glyph(c, icon, [x + HEAD_GLYPH / 2.0, band], HEAD_GLYPH, 1.25, ink);
                x += HEAD_GLYPH + HEAD_GAP;
            }
            c.label_at(title, [x, band - title.size[1] / 2.0], head_font(paint), ink, Align::Start);
        }
        titles
    }

    fn edges(&self, c: &mut Canvas, edges: &[Edge], labels: &[Option<Measured>], titles: &[[f32; 4]], paint: &DiagramStyle) {
        let paths: Vec<Vec<[f32; 2]>> = (0..edges.len()).map(|i| self.path(i)).collect();
        let mut taken: HashMap<Spot, f32> = HashMap::new();
        let places: Vec<Option<([f32; 2], [f32; 4])>> = (0..edges.len())
            .map(|i| {
                let (spot, m) = (self.spots[i]?, labels[i].as_ref()?);
                let s = label_box(m);
                let mut at = self.label_at(spot, i, &paths[i]);
                // Edges written twice between the same sides stack their labels.
                let used = taken.entry(spot).or_insert(0.0);
                at[1] += *used;
                *used += s[1] + 2.0;
                Some((at, [at[0] - s[0] / 2.0, at[1] - s[1] / 2.0, at[0] + s[0] / 2.0, at[1] + s[1] / 2.0]))
            })
            .collect();
        for (i, e) in edges.iter().enumerate() {
            c.part(Some(Part::Index(Kind::Edge, i)));
            let start = c.ops.len();
            let path = &paths[i];
            let n = path.len();
            let (into, out) = (unit(path[n - 2], path[n - 1]), unit(path[1], path[0]));
            let mut line = path.clone();
            line[0] = back(path[0], out, inset(e.start));
            line[n - 1] = back(path[n - 1], into, inset(e.end));
            let mut runs = vec![rounded(&line)];
            runs.extend(self.d.links[i].ends.iter().filter_map(|&end| self.stub(end)));
            for gap in titles.iter().copied().chain(places.iter().flatten().map(|p| p.1)) {
                runs = runs.iter().flat_map(|r| outside(r, gap)).collect();
            }
            connector(c, &runs, [(path[0], out), (path[n - 1], into)], e, paint);
            let mut lit = None;
            if let (Some((at, g)), Some(m)) = (places[i], &labels[i]) {
                let back = self.frames.iter().filter(|f| (f[0]..=f[2]).contains(&at[0]) && (f[1]..=f[3]).contains(&at[1])).fold(paint.surface, |b, _| over_color(paint.cluster_fill, b));
                c.fill(rounded_rect(g[0] + 1.0, g[1] + 1.0, g[2] - 1.0, g[3] - 1.0, 4.0), over_color(paint.text.alpha(0.05), back));
                lit = Some((c.labels.len(), g, back));
                c.label(m, at, edge_font(paint), paint.text.alpha(paint.text.a * 0.86), Align::Center);
            }
            c.trace(e.from, e.to, start, paint.line, lit);
        }
    }

    fn services(&self, c: &mut Canvas, paint: &DiagramStyle) {
        let ink = paint.text.alpha(paint.text.a * 0.82);
        for (n, node) in self.d.nodes.iter().enumerate() {
            let NodeKind::Service { icon, .. } = &node.kind else { continue };
            let (at, b) = (self.middle(n), &self.bodies[n]);
            let tile = rounded_rect(at[0] - b.tile / 2.0, at[1] - TILE / 2.0, at[0] + b.tile / 2.0, at[1] + TILE / 2.0, 8.0);
            c.region(n, tile.clone());
            c.part(Some(Part::Index(Kind::Node, n)));
            c.shape(tile, paint.node_fill, paint.node_border, 1.0);
            if let Some(m) = &b.badge {
                c.label(m, at, head_font(paint), ink, Align::Center);
            } else if let Some(icon) = icon {
                glyph(c, *icon, at, GLYPH, 1.5, ink);
            }
            c.label(&b.title, [at[0], at[1] + TILE / 2.0 + TITLE_GAP + b.title.size[1] / 2.0], paint.font, paint.text, Align::Center);
        }
    }
}

fn glyph(c: &mut Canvas, icon: Icon, center: [f32; 2], size: f32, width: f32, ink: Color) {
    let k = size / 24.0;
    for (points, closed) in icon.strokes() {
        c.stroke(points.into_iter().map(|p| [center[0] + (p[0] - 12.0) * k, center[1] + (p[1] - 12.0) * k]).collect(), closed, width, ink);
    }
}

fn head_height(icon: Option<Icon>, title: &Measured) -> f32 {
    let tall = title.size[1].max(if icon.is_some() { HEAD_GLYPH } else { 0.0 });
    if tall > 0.0 { HEAD[1] + tall + HEAD_FOOT } else { PAD }
}

/// Every group after the ones inside it.
fn inner_first(d: &Architecture) -> Vec<usize> {
    let mut order: Vec<usize> = (0..d.groups.len()).collect();
    order.sort_by_key(|&g| std::cmp::Reverse(d.around(Some(g)).count()));
    order
}

/// How far each group's border sits outside its cells: past the borders inside it that share an edge.
fn pads(d: &Architecture, cells: &Cells, heads: &[Measured]) -> Vec<[f32; 4]> {
    let mut within = vec![[0.0f32; 4]; d.groups.len()];
    let mut out = within.clone();
    for g in inner_first(d) {
        let own = [PAD, head_height(d.groups[g].icon, &heads[g]), PAD, PAD];
        out[g] = [0, 1, 2, 3].map(|s| within[g][s] + own[s]);
        if let Some(p) = d.groups[g].parent {
            for s in 0..4 {
                if cells.groups[g][s] == cells.groups[p][s] {
                    within[p][s] = within[p][s].max(out[g][s]);
                }
            }
        }
    }
    out
}

fn crosses(a: Point, b: Point, s: Spot) -> bool {
    let (along, across) = if s.across { (0, 1) } else { (1, 0) };
    let gap = 2 * s.gap as i32;
    a[across] == s.track && b[across] == s.track && a[along].min(b[along]) < gap && gap < a[along].max(b[along])
}

/// Where each label goes: over a gap its edge runs straight across, away from other edges when it
/// can be, on the longest stretch, between groups rather than in one, nearest its middle.
fn spots(cells: &Cells, paths: &[Vec<Point>], labels: &[Option<Measured>]) -> Vec<Option<Spot>> {
    let over = |path: &[Point]| -> Vec<(Spot, i32, i32)> {
        path.windows(2)
            .flat_map(|w| {
                let across = w[0][1] == w[1][1];
                let (along, track) = if across { (0, w[0][1]) } else { (1, w[0][0]) };
                let (from, to) = (w[0][along].min(w[1][along]), w[0][along].max(w[1][along]));
                (from + 1..to).filter(|t| t % 2 == 0).map(move |t| (Spot { across, track, gap: t as usize / 2 }, to - from, (2 * t - from - to).abs()))
            })
            .collect()
    };
    // How many groups hold both sides of the gap.
    let depth = |s: &Spot| {
        let (along, across) = if s.across { (0, 1) } else { (1, 0) };
        let gap = 2 * s.gap as i32;
        let holds = |g: &&[i32; 4]| 2 * g[along] < gap && gap <= 2 * g[along + 2] && (2 * g[across]..=2 * g[across + 2] + 2).contains(&s.track);
        cells.groups.iter().filter(holds).count()
    };
    let mut users: HashMap<Spot, usize> = HashMap::new();
    for path in paths {
        for (s, ..) in over(path) {
            *users.entry(s).or_insert(0) += 1;
        }
    }
    let mut labelled: HashMap<Spot, usize> = HashMap::new();
    paths
        .iter()
        .zip(labels)
        .map(|(path, label)| {
            label.as_ref()?;
            let spot = over(path).into_iter().min_by_key(|(s, len, off)| (labelled.get(s).copied(), users[s], -len, depth(s), *off))?.0;
            *labelled.entry(spot).or_insert(0) += 1;
            Some(spot)
        })
        .collect()
}

/// `tip` taken back `by` from the way `dir` points.
fn back(tip: [f32; 2], dir: [f32; 2], by: f32) -> [f32; 2] {
    [tip[0] - dir[0] * by, tip[1] - dir[1] * by]
}

/// `path` with its corners rounded.
fn rounded(path: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = vec![path[0]];
    for w in path.windows(3) {
        let [a, b, c] = [w[0], w[1], w[2]];
        let r = BEND.min(dist(a, b) / 2.0).min(dist(b, c) / 2.0);
        if r < 0.5 {
            out.push(b);
            continue;
        }
        let (p, q) = (lerp(b, a, r / dist(a, b)), lerp(b, c, r / dist(b, c)));
        // The quarter circle that leaves one line and joins the other.
        let center = [p[0] + q[0] - b[0], p[1] + q[1] - b[1]];
        out.extend((0..=6).map(|i| {
            let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_2 / 6.0).sin_cos();
            [center[0] + (p[0] - center[0]) * k + (q[0] - center[0]) * s, center[1] + (p[1] - center[1]) * k + (q[1] - center[1]) * s]
        }));
    }
    out.push(path[path.len() - 1]);
    out
}

#[cfg(test)]
#[path = "draw_tests.rs"]
pub(super) mod tests;
