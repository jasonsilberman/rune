//! Which way each edge runs between the cells of the grid.
//!
//! Edges run on tracks: odd ones through the middle of a column or row, even ones in the gap
//! before it. Each takes the shortest way with the fewest bends that crosses no service, sharing
//! a line only with edges that end at the same place. Edges side by side in one gap get a lane each.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use super::grid::Cells;
use super::{Architecture, End};

/// A column track and a row track.
pub(super) type Point = [i32; 2];

pub(super) struct Routes {
    /// Each edge's corners, from end to end.
    pub paths: Vec<Vec<Point>>,
    /// The lane of each edge's stretch in a gap, by edge and by which stretch it is.
    pub lanes: HashMap<(usize, usize), usize>,
    /// How many lanes each gap has: between columns, then between rows.
    pub counts: [Vec<usize>; 2],
}

const STEP: u32 = 4;
/// A step along a line that already goes to the same place.
const JOINED: u32 = 3;
const BEND: u32 = 14;
/// A step through a group neither end is in.
const FOREIGN: u32 = 4;
const CROSSING: u32 = 2;
/// A step along another edge's line, in a gap (where it can move aside) and in a row or column.
const BESIDE: u32 = 1;
const OVER: u32 = 12;
/// How much searching one edge, and all of them, may take before the rest go by the gaps alone.
const EDGE_WORK: usize = 40_000;
const WORK: usize = 400_000;

pub(super) fn route(d: &Architecture, cells: &Cells) -> Routes {
    let mut r = Router {
        size: [2 * cells.size[0] as i32 + 1, 2 * cells.size[1] as i32 + 1],
        taken: cells.nodes.iter().map(|&c| middle(c)).enumerate().map(|(n, p)| (p, n)).collect(),
        used: HashMap::new(),
        work: 0,
    };
    let door = |e: End| -> Point {
        let u = e.side.dir();
        let at = middle(cells.nodes[e.node]);
        let Some(g) = e.group else { return [at[0] + u[0], at[1] + u[1]] };
        let [l, t, right, b] = cells.groups[g];
        if e.side.across() { [if u[0] > 0 { 2 * right + 2 } else { 2 * l }, at[1]] } else { [at[0], if u[1] > 0 { 2 * b + 2 } else { 2 * t }] }
    };
    // Straight edges first, so the ones that have to bend make way for them.
    let mut order: Vec<usize> = (0..d.links.len()).collect();
    order.sort_by_key(|&i| {
        let [a, b] = d.links[i].ends;
        let (p, q) = (cells.nodes[a.node], cells.nodes[b.node]);
        let bends = if a.side.facing(b.side) { i32::from(p[usize::from(a.side.across())] != q[usize::from(a.side.across())]) * 2 } else { 1 };
        (bends, (p[0] - q[0]).abs() + (p[1] - q[1]).abs())
    });
    let mut paths = vec![Vec::new(); d.links.len()];
    for i in order {
        let ends = d.links[i].ends;
        let foreign: Vec<[i32; 4]> = (0..d.groups.len())
            .filter(|&g| ends.iter().all(|e| !d.holds(g, e.node)))
            .map(|g| cells.groups[g].map(|c| 2 * c + 1))
            .collect();
        let doors = ends.map(door);
        let run = r.search(ends, doors, &foreign).unwrap_or_else(|| by_the_gaps(doors));
        r.mark(ends, &run);
        // From the middle of the cell each door opens out of: the service's, or its group's edge.
        let cell = |i: usize| {
            let u = ends[i].side.dir();
            [doors[i][0] - u[0], doors[i][1] - u[1]]
        };
        let path: Vec<Point> = std::iter::once(cell(0)).chain(run).chain([cell(1)]).collect();
        paths[i] = corners(&path);
    }
    let (lanes, counts) = lanes(d, &paths, cells.size);
    Routes { paths, lanes, counts }
}

fn middle(c: [i32; 2]) -> Point {
    [2 * c[0] + 1, 2 * c[1] + 1]
}

/// Whether two edges end at the same place, and so may share a line to it.
pub(super) fn together(d: &Architecture, a: usize, b: usize) -> bool {
    d.links[a].ends.iter().any(|e| d.links[b].ends.contains(e))
}

struct Router {
    size: Point,
    taken: HashMap<Point, usize>,
    /// The ends of the edges through each point, and whether they run across there.
    used: HashMap<(Point, bool), Vec<[End; 2]>>,
    work: usize,
}

/// A place a search has got to, with the way it was going.
type State = (Point, [i32; 2]);

impl Router {
    /// The cheapest way between two doors, `None` past the search's bounds.
    fn search(&mut self, ends: [End; 2], doors: [Point; 2], foreign: &[[i32; 4]]) -> Option<Vec<Point>> {
        let goal: State = (doors[1], ends[1].side.dir().map(|v| -v));
        let start: State = (doors[0], ends[0].side.dir());
        let ahead = |p: Point| STEP * ((p[0] - goal.0[0]).abs() + (p[1] - goal.0[1]).abs()) as u32;
        let mut best: HashMap<State, (u32, State)> = HashMap::from([(start, (0, start))]);
        let mut open = BinaryHeap::from([Reverse((ahead(start.0), 0, start))]);
        for _ in 0..EDGE_WORK {
            let Reverse((_, spent, at)) = open.pop()?;
            if at == goal {
                let mut run = vec![at.0];
                let mut s = at;
                while s != start {
                    s = best[&s].1;
                    run.push(s.0);
                }
                run.reverse();
                run.dedup();
                return Some(run);
            }
            self.work += 1;
            if self.work > WORK {
                return None;
            }
            if best[&at].0 < spent {
                continue;
            }
            let (p, way) = at;
            for next in [[1, 0], [0, 1], [-1, 0], [0, -1]] {
                if next == [-way[0], -way[1]] {
                    continue;
                }
                // At the goal only the turn into the service is left.
                let bend = if next == way { 0 } else { BEND };
                let q = [p[0] + next[0], p[1] + next[1]];
                let mut reached = Vec::new();
                if p == goal.0 && next == goal.1 {
                    reached.push((goal, bend));
                }
                let inside = (0..2).all(|a| (0..self.size[a]).contains(&q[a]));
                if inside && !self.taken.contains_key(&q) {
                    reached.push(((q, next), bend + self.step(ends, q, next[1] == 0, foreign)));
                }
                for (s, by) in reached {
                    let cost = spent + by;
                    if best.get(&s).is_none_or(|b| cost < b.0) {
                        best.insert(s, (cost, at));
                        open.push(Reverse((cost + ahead(s.0), cost, s)));
                    }
                }
            }
        }
        None
    }

    fn step(&self, ends: [End; 2], q: Point, across: bool, foreign: &[[i32; 4]]) -> u32 {
        let track = if across { q[1] } else { q[0] };
        let along = match self.used.get(&(q, across)) {
            Some(users) if users.iter().all(|u| u.iter().any(|e| ends.contains(e))) => JOINED,
            Some(_) => STEP + if track % 2 == 0 { BESIDE } else { OVER },
            None => STEP,
        };
        let crossing = if self.used.contains_key(&(q, !across)) { CROSSING } else { 0 };
        let within = foreign.iter().any(|b| (b[0]..=b[2]).contains(&q[0]) && (b[1]..=b[3]).contains(&q[1]));
        along + crossing + if within { FOREIGN } else { 0 }
    }

    /// Notes every point `run` goes through, for the edges after it.
    fn mark(&mut self, ends: [End; 2], run: &[Point]) {
        for w in run.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            for k in 0..=d[0].abs().max(d[1].abs()) {
                let p = [w[0][0] + d[0].signum() * k, w[0][1] + d[1].signum() * k];
                self.used.entry((p, d[1] == 0)).or_default().push(ends);
            }
        }
    }
}

/// The way between two doors that only runs in gaps, where no service stands.
fn by_the_gaps([a, b]: [Point; 2]) -> Vec<Point> {
    let even = |v: i32| if v % 2 == 0 { v } else { v + 1 };
    // A door is in a gap one way and level with its service the other.
    if a[0] % 2 == 0 {
        let y = even(b[1]);
        vec![a, [a[0], y], [b[0], y], b]
    } else {
        let x = even(b[0]);
        vec![a, [x, a[1]], [x, b[1]], b]
    }
}

/// `path` without the points it runs straight through.
fn corners(path: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for &p in path {
        if out.last() == Some(&p) {
            continue;
        }
        while let [.., a, b] = out[..]
            && ((a[0] == b[0] && b[0] == p[0]) || (a[1] == b[1] && b[1] == p[1]))
        {
            out.pop();
        }
        out.push(p);
    }
    out
}

/// One edge's straight stretch in a gap: from where to where along it.
struct Stretch {
    link: usize,
    index: usize,
    from: i32,
    to: i32,
}

type Lanes = HashMap<(usize, usize), usize>;

/// A lane for every stretch in a gap, so no two edges that end apart run on one line.
fn lanes(d: &Architecture, paths: &[Vec<Point>], size: [usize; 2]) -> (Lanes, [Vec<usize>; 2]) {
    let mut gaps: [Vec<Vec<Stretch>>; 2] = size.map(|n| (0..=n).map(|_| Vec::new()).collect());
    for (link, path) in paths.iter().enumerate() {
        for (index, w) in path.windows(2).enumerate() {
            let axis = usize::from(w[0][0] != w[1][0]);
            let (track, along) = (w[0][axis], 1 - axis);
            if track % 2 == 0 {
                gaps[axis][track as usize / 2].push(Stretch { link, index, from: w[0][along].min(w[1][along]), to: w[0][along].max(w[1][along]) });
            }
        }
    }
    let mut out = Lanes::new();
    let counts = gaps.map(|gaps| {
        gaps.into_iter()
            .map(|mut stretches| {
                stretches.sort_by_key(|s| (s.from, s.to));
                let mut lanes: Vec<Vec<Stretch>> = Vec::new();
                for s in stretches {
                    let meets = |o: &Stretch| o.from <= s.to && s.from <= o.to;
                    let fits = |lane: &[Stretch]| lane.iter().all(|o| !meets(o) || o.link == s.link || together(d, o.link, s.link));
                    let joins = |lane: &[Stretch]| lane.iter().any(|o| meets(o) && o.link != s.link);
                    let at = lanes.iter().position(|l| fits(l) && joins(l)).or_else(|| lanes.iter().position(|l| fits(l))).unwrap_or(lanes.len());
                    out.insert((s.link, s.index), at);
                    if at == lanes.len() {
                        lanes.push(Vec::new());
                    }
                    lanes[at].push(s);
                }
                lanes.len()
            })
            .collect()
    });
    (out, counts)
}
