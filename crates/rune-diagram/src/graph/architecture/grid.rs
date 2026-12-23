//! Which cell of a grid each service sits in.
//!
//! Each group is laid out on its own, innermost first, and is then one solid block of cells in the
//! group around it, so nothing lands inside a group that isn't in it. Within a group the blocks
//! joined by edges are placed one after another, each in the free place that best keeps the sides
//! its edges name, then moved for as long as that keeps them better. Edges that contradict each
//! other so cost a detour, never an overlap. Parts no edge joins sit side by side.

use std::collections::{HashMap, HashSet, VecDeque};

use super::{Architecture, Side};

type Cell = [i32; 2];

pub(super) struct Cells {
    /// Each node's column and row.
    pub nodes: Vec<Cell>,
    /// Each group's first and last column and row: `[left, top, right, bottom]`.
    pub groups: Vec<[i32; 4]>,
    pub size: [usize; 2],
}

/// What stands in a group: a node or a whole group inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Item {
    Node(usize),
    Group(usize),
}

/// How two nodes should sit, seen from one of them: the sides an edge joins (`theirs`, then
/// `mine`), or the way along a shared row or column from them to me.
#[derive(Clone, Copy, Debug)]
enum Rel {
    Edge(Side, Side),
    Along(Side),
}

#[derive(Clone, Copy, Debug)]
struct Tie {
    nodes: [usize; 2],
    /// Seen from the second node.
    rel: Rel,
}

impl Tie {
    /// The other node, mine, and how they sit seen from mine, for the end `i`.
    fn seen(&self, i: usize) -> (usize, usize, Rel) {
        let rel = match (i, self.rel) {
            (1, rel) => rel,
            (_, Rel::Edge(a, b)) => Rel::Edge(b, a),
            (_, Rel::Along(s)) => Rel::Along(opposite(s)),
        };
        (self.nodes[1 - i], self.nodes[i], rel)
    }
}

fn opposite(s: Side) -> Side {
    match s {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
    }
}

/// How far `d` runs toward `s`, and how far off that line it ends.
fn split(d: Cell, s: Side) -> (i32, i32) {
    let u = s.dir();
    (d[0] * u[0] + d[1] * u[1], if s.across() { d[1] } else { d[0] })
}

/// How badly a node `d` cells from its neighbour sits for `rel`: nothing one step along, most on
/// the wrong side.
fn cost(rel: Rel, d: Cell) -> i32 {
    let far = |n: i32| if n > 0 { 2 * (n - 1) } else { 50 - 5 * n };
    match rel {
        Rel::Edge(theirs, mine) if theirs.facing(mine) => {
            let (along, off) = split(d, theirs);
            let off = off.abs();
            far(along) * if along > 0 { 1 } else { 2 } + if off > 0 { 10 + 4 * off } else { 0 }
        }
        Rel::Edge(theirs, mine) if theirs == mine => {
            let (along, off) = split(d, theirs);
            8 * along.abs() + if off == 0 { 40 } else { 2 * (off.abs() - 1) }
        }
        Rel::Edge(theirs, mine) => far(split(d, theirs).0) + far(split(d, opposite(mine)).0),
        Rel::Along(s) => {
            let (along, off) = split(d, s);
            200 * off.abs() + if along > 0 { 2 * (along - 1) } else { 200 - 5 * along }
        }
    }
}

pub(super) fn place(d: &Architecture) -> Cells {
    let plan = Plan::new(d);
    let first = plan.lay_out(None);
    // Loose parts of a group take the order of what they join outside it, known only now.
    let second = plan.lay_out(Some(&first));
    let best = if plan.cost(&second) < plan.cost(&first) { second } else { first };
    compact(d, best)
}

struct Plan<'a> {
    d: &'a Architecture,
    /// What stands in the diagram itself, then in each group.
    items: Vec<Vec<Item>>,
    /// The ties between those, by the innermost group that holds both ends.
    ties: Vec<Vec<Tie>>,
    /// For each group, its edges to outside it: the node inside, its side, the node outside.
    out: Vec<Vec<(usize, Side, usize)>>,
    /// Each node's place in the tree, outermost group first, ending with itself.
    paths: Vec<Vec<Item>>,
}

/// A laid-out run of items, from its own top left.
struct Part {
    size: Cell,
    items: Vec<(Item, Cell)>,
}

impl<'a> Plan<'a> {
    fn new(d: &'a Architecture) -> Self {
        let slots = d.groups.len() + 1;
        let mut items = vec![Vec::new(); slots];
        for (n, node) in d.nodes.iter().enumerate() {
            items[node.group.map_or(0, |g| g + 1)].push(Item::Node(n));
        }
        for (g, group) in d.groups.iter().enumerate() {
            items[group.parent.map_or(0, |p| p + 1)].push(Item::Group(g));
        }
        let paths: Vec<Vec<Item>> = (0..d.nodes.len())
            .map(|n| {
                let mut path: Vec<Item> = d.around(d.nodes[n].group).map(Item::Group).collect();
                path.reverse();
                path.push(Item::Node(n));
                path
            })
            .collect();
        let mut plan = Plan { d, items, ties: vec![Vec::new(); slots], out: vec![Vec::new(); slots], paths };
        for a in &d.aligns {
            let along = if a.row { Side::Right } else { Side::Bottom };
            for w in a.members.windows(2) {
                plan.tie(Tie { nodes: [w[0], w[1]], rel: Rel::Along(along) });
            }
        }
        for l in &d.links {
            let [a, b] = l.ends;
            let Some(shared) = plan.tie(Tie { nodes: [a.node, b.node], rel: Rel::Edge(a.side, b.side) }) else { continue };
            for (me, other) in [(a, b), (b, a)] {
                for item in &plan.paths[me.node][shared..] {
                    if let Item::Group(g) = item {
                        plan.out[g + 1].push((me.node, me.side, other.node));
                    }
                }
            }
        }
        plan
    }

    /// Keeps `t` with the innermost group around both its nodes, and says how deep that is.
    fn tie(&mut self, t: Tie) -> Option<usize> {
        if t.nodes[0] == t.nodes[1] {
            return None;
        }
        let shared = self.shared(t.nodes);
        let slot = self.slot(t.nodes[0], shared);
        self.ties[slot].push(t);
        Some(shared)
    }

    fn shared(&self, [a, b]: [usize; 2]) -> usize {
        self.paths[a].iter().zip(&self.paths[b]).take_while(|(a, b)| a == b).count()
    }

    fn slot(&self, node: usize, shared: usize) -> usize {
        match shared.checked_sub(1).map(|i| self.paths[node][i]) {
            Some(Item::Group(g)) => g + 1,
            _ => 0,
        }
    }

    fn cost(&self, cells: &[Cell]) -> i32 {
        self.ties.iter().flatten().map(|t| cost(t.rel, minus(cells[t.nodes[1]], cells[t.nodes[0]]))).sum()
    }

    fn lay_out(&self, last: Option<&[Cell]>) -> Vec<Cell> {
        let mut cells = vec![[0, 0]; self.d.nodes.len()];
        self.group(0, last, &mut cells);
        cells
    }

    /// Lays out slot `s`, leaving each node in it its cell from the slot's top left; returns the
    /// slot's size.
    fn group(&self, s: usize, last: Option<&[Cell]>, cells: &mut [Cell]) -> Cell {
        let items = &self.items[s];
        let sizes: Vec<Cell> = items
            .iter()
            .map(|i| match i {
                Item::Node(_) => [1, 1],
                Item::Group(g) => self.group(g + 1, last, cells),
            })
            .collect();
        let at: HashMap<Item, usize> = items.iter().enumerate().map(|(i, &item)| (item, i)).collect();
        let mut ties: Vec<Vec<(Tie, usize)>> = vec![Vec::new(); items.len()];
        let mut ends = Vec::new();
        for t in &self.ties[s] {
            let shared = self.shared(t.nodes);
            let pair = t.nodes.map(|n| at[&self.paths[n][shared]]);
            ties[pair[0]].push((*t, 0));
            ties[pair[1]].push((*t, 1));
            ends.push(pair);
        }
        let mut parts = Vec::new();
        let mut seen = vec![false; items.len()];
        for start in 0..items.len() {
            if seen[start] {
                continue;
            }
            let order = reach(start, &ties, &at, &mut seen, |n, t: &Tie| self.paths[n][self.shared(t.nodes)]);
            let mut board = Board { sizes: &sizes, ties: &ties, cells, owner: HashMap::new(), places: vec![None; items.len()], of: HashMap::new() };
            for t in order.iter().flat_map(|&i| &ties[i]) {
                for n in t.0.nodes {
                    board.of.insert(n, at[&self.paths[n][self.shared(t.0.nodes)]]);
                }
            }
            board.solve(&order);
            let placed: Vec<(usize, Cell)> = order.iter().map(|&i| (i, board.places[i].unwrap_or_default())).collect();
            let low = placed.iter().fold([i32::MAX; 2], |l, (_, p)| [l[0].min(p[0]), l[1].min(p[1])]);
            let high = placed.iter().fold([0; 2], |h, &(i, p)| [h[0].max(p[0] - low[0] + sizes[i][0]), h[1].max(p[1] - low[1] + sizes[i][1])]);
            parts.push(Part { size: high, items: placed.into_iter().map(|(i, p)| (items[i], minus(p, low))).collect() });
        }
        let (corners, size) = self.pack(s, &mut parts, last);
        for (part, corner) in parts.iter().zip(corners) {
            for &(item, p) in &part.items {
                self.shift(item, plus(p, corner), cells);
            }
        }
        size
    }

    fn shift(&self, item: Item, by: Cell, cells: &mut [Cell]) {
        match item {
            Item::Node(n) => cells[n] = plus(cells[n], by),
            Item::Group(g) => self.items[g + 1].iter().for_each(|&i| self.shift(i, by, cells)),
        }
    }

    /// Where each of a slot's loose parts goes: stacked when their edges leave sideways, in a row
    /// when they leave up or down, else side by side, in rows about twice as wide as tall past six columns.
    fn pack(&self, s: usize, parts: &mut Vec<Part>, last: Option<&[Cell]>) -> (Vec<Cell>, Cell) {
        let sideways = self.out[s].iter().filter(|o| o.1.across()).count();
        let upright = self.out[s].len() - sideways;
        let total: i32 = parts.iter().map(|p| p.size[0]).sum();
        let widest = parts.iter().map(|p| p.size[0]).max().unwrap_or(0);
        let room = match sideways.cmp(&upright) {
            std::cmp::Ordering::Greater => widest.min(1),
            std::cmp::Ordering::Less => total,
            std::cmp::Ordering::Equal => {
                let area: i32 = parts.iter().map(|p| p.size[0] * p.size[1]).sum();
                let wide = widest.max(6).max((2.0 * area as f32).sqrt().ceil() as i32);
                let rows = (total + wide - 1) / wide.max(1);
                widest.max((total + rows - 1) / rows.max(1))
            }
        };
        if let Some(last) = last
            && sideways != upright
        {
            let axis = usize::from(sideways > upright);
            let mut keyed: Vec<(i32, Part)> = parts.drain(..).map(|p| (self.pull(s, &p, last, axis), p)).collect();
            keyed.sort_by_key(|k| k.0);
            parts.extend(keyed.into_iter().map(|k| k.1));
        }
        let mut corners = Vec::new();
        let (mut at, mut tall, mut size) = ([0, 0], 0, [0, 0]);
        for p in parts.iter() {
            if at[0] > 0 && at[0] + p.size[0] > room {
                at = [0, at[1] + tall];
                tall = 0;
            }
            corners.push(at);
            size = [size[0].max(at[0] + p.size[0]), size[1].max(at[1] + p.size[1])];
            tall = tall.max(p.size[1]);
            at[0] += p.size[0];
        }
        (corners, size)
    }

    /// Where along `axis` the things outside slot `s` that `part` joins sat, or last when it
    /// joins none.
    fn pull(&self, s: usize, part: &Part, last: &[Cell], axis: usize) -> i32 {
        let depth = self.d.around(s.checked_sub(1)).count();
        let mine: HashSet<Item> = part.items.iter().map(|i| i.0).collect();
        let (mut sum, mut n) = (0, 0);
        for &(inside, _, outside) in &self.out[s] {
            if mine.contains(&self.paths[inside][depth]) {
                sum += 100 * last[outside][axis];
                n += 1;
            }
        }
        if n == 0 { i32::MAX } else { sum / n }
    }
}

/// The items `start` is tied to, through others too, nearest first.
fn reach(start: usize, ties: &[Vec<(Tie, usize)>], at: &HashMap<Item, usize>, seen: &mut [bool], item: impl Fn(usize, &Tie) -> Item) -> Vec<usize> {
    let mut order = Vec::new();
    let mut queue = VecDeque::from([start]);
    seen[start] = true;
    while let Some(i) = queue.pop_front() {
        order.push(i);
        for (t, end) in &ties[i] {
            let next = at[&item(t.nodes[1 - end], t)];
            if !seen[next] {
                seen[next] = true;
                queue.push_back(next);
            }
        }
    }
    order
}

/// One connected run of blocks being placed.
struct Board<'a> {
    sizes: &'a [Cell],
    /// Each block's ties, and which end of each it is.
    ties: &'a [Vec<(Tie, usize)>],
    /// Each node's cell from its block's top left.
    cells: &'a [Cell],
    /// Which block has each taken cell.
    owner: HashMap<Cell, usize>,
    places: Vec<Option<Cell>>,
    /// Which block holds each tied node.
    of: HashMap<usize, usize>,
}

/// How many times every block may move to a better place.
const ROUNDS: usize = 4;
/// How many free places to weigh each way from the one an edge asks for.
const TRIES: usize = 2;

impl Board<'_> {
    fn solve(&mut self, order: &[usize]) {
        for &i in order {
            let p = self.best(i).map_or([0, 0], |b| b.1);
            self.put(i, p);
        }
        for _ in 0..ROUNDS {
            let mut moved = false;
            for &i in order {
                let Some(was) = self.places[i] else { continue };
                self.take(i, was);
                let wires = self.wires();
                let now = self.weigh(i, was, &wires);
                let to = self.best(i).filter(|b| b.0 < now).map(|b| b.1);
                moved |= to.is_some();
                self.put(i, to.unwrap_or(was));
                moved |= now > 0 && to.is_none() && self.trade(i, was);
            }
            if !moved {
                break;
            }
        }
        self.settle_fans(order);
    }

    /// Puts block `i`, at `was`, where an edge asks for it by moving the one block in the way, when
    /// the two sit better so.
    fn trade(&mut self, i: usize, was: Cell) -> bool {
        let spots: Vec<Cell> = self.ties[i].iter().flat_map(|(t, end)| self.asked(i, t.seen(*end))).collect();
        for spot in spots {
            let mut there = self.area(i, spot).filter_map(|c| self.owner.get(&c).copied()).filter(|&o| o != i);
            let Some(j) = there.next() else { continue };
            if there.any(|o| o != j) {
                continue;
            }
            let Some(home) = self.places[j] else { continue };
            let before = self.strain(i) + self.strain(j);
            self.take(i, was);
            self.take(j, home);
            self.put(i, spot);
            if let Some((_, p)) = self.best(j) {
                self.put(j, p);
                if self.strain(i) + self.strain(j) < before {
                    return true;
                }
                self.take(j, p);
            }
            self.take(i, spot);
            self.put(i, was);
            self.put(j, home);
        }
        false
    }

    /// How badly block `i` sits where it is.
    fn strain(&mut self, i: usize) -> i32 {
        let Some(p) = self.places[i] else { return 0 };
        self.take(i, p);
        let strain = self.weigh(i, p, &self.wires());
        self.put(i, p);
        strain
    }

    fn area(&self, i: usize, p: Cell) -> impl Iterator<Item = Cell> + use<> {
        let [w, h] = self.sizes[i];
        (0..h).flat_map(move |y| (0..w).map(move |x| [p[0] + x, p[1] + y]))
    }

    fn put(&mut self, i: usize, p: Cell) {
        self.owner.extend(self.area(i, p).map(|c| (c, i)));
        self.places[i] = Some(p);
    }

    fn take(&mut self, i: usize, p: Cell) {
        for c in self.area(i, p) {
            self.owner.remove(&c);
        }
        self.places[i] = None;
    }

    fn free(&self, i: usize, p: Cell) -> bool {
        self.area(i, p).all(|c| !self.owner.contains_key(&c))
    }

    /// The cells straight edges between placed blocks run through.
    fn wires(&self) -> HashSet<Cell> {
        let mut out = HashSet::new();
        for (t, end) in self.ties.iter().flatten() {
            if *end == 0
                && let (Some(&a), Some(&b)) = (self.of.get(&t.nodes[0]), self.of.get(&t.nodes[1]))
                && let (Some(pa), Some(pb)) = (self.places[a], self.places[b])
            {
                out.extend(between(t.rel, plus(pa, self.cells[t.nodes[0]]), plus(pb, self.cells[t.nodes[1]])));
            }
        }
        out
    }

    /// How badly block `i` would sit at `p`.
    fn weigh(&self, i: usize, p: Cell, wires: &HashSet<Cell>) -> i32 {
        let on_wires = if wires.is_empty() { 0 } else { self.area(i, p).filter(|c| wires.contains(c)).count() as i32 };
        let ties: i32 = self.ties[i]
            .iter()
            .filter_map(|(t, end)| {
                let (other, mine, rel) = t.seen(*end);
                let from = self.of[&other];
                let there = plus(self.places[from]?, self.cells[other]);
                let here = plus(p, self.cells[mine]);
                let blocked = between(rel, there, here).any(|c| self.owner.get(&c).is_some_and(|&o| o != from && o != i));
                Some(cost(rel, minus(here, there)) + if blocked { 25 } else { 0 })
            })
            .sum();
        ties + 15 * on_wires
    }

    /// The best free place for block `i` beside what it is tied to, with how badly it sits there.
    fn best(&self, i: usize) -> Option<(i32, Cell)> {
        let wires = self.wires();
        let mut tried = HashSet::new();
        let mut best: Option<(i32, Cell)> = None;
        for (t, end) in &self.ties[i] {
            for ideal in self.asked(i, t.seen(*end)) {
                for step in [[0, 1], [0, -1], [1, 0], [-1, 0]] {
                    let free = (0..).map(|k| [ideal[0] + step[0] * k, ideal[1] + step[1] * k]).filter(|&p| self.free(i, p));
                    for p in free.take(TRIES) {
                        if tried.insert(p) {
                            let w = self.weigh(i, p, &wires);
                            if best.is_none_or(|b| w < b.0) {
                                best = Some((w, p));
                            }
                        }
                    }
                }
            }
        }
        best
    }

    /// Where one tie would have block `i`, clear of the block at its other end.
    fn asked(&self, i: usize, (other, mine, rel): (usize, usize, Rel)) -> Vec<Cell> {
        let from = self.of[&other];
        let Some(p) = self.places[from] else { return Vec::new() };
        let (them, me) = (self.sizes[from], self.sizes[i]);
        let there = plus(p, self.cells[other]);
        let level = minus(there, self.cells[mine]);
        // Past the whole of the other block, or only past the node's own row or column in it.
        let beyond = |s: Side, whole: bool| {
            let a = usize::from(!s.across());
            let (start, len) = if whole { (p[a], them[a]) } else { (there[a], 1) };
            if s.dir()[a] > 0 { start + len } else { start - me[a] }
        };
        let straight = |s: Side| if s.across() { [beyond(s, true), level[1]] } else { [level[0], beyond(s, true)] };
        match rel {
            Rel::Along(s) => vec![straight(s)],
            Rel::Edge(theirs, mine) if theirs.facing(mine) => vec![straight(theirs)],
            Rel::Edge(theirs, mine) if theirs == mine => {
                if theirs.across() { vec![straight(Side::Bottom), straight(Side::Top)] } else { vec![straight(Side::Right), straight(Side::Left)] }
            }
            Rel::Edge(theirs, mine) => {
                let turn = opposite(mine);
                [(true, false), (false, true)]
                    .map(|(a, b)| if theirs.across() { [beyond(theirs, a), beyond(turn, b)] } else { [beyond(turn, b), beyond(theirs, a)] })
                    .to_vec()
            }
        }
    }

    /// Blocks that hang off the same side of one node, and nothing else, take their places in the
    /// order they were written.
    fn settle_fans(&mut self, order: &[usize]) {
        let mut fans: HashMap<(usize, Side, Side, Cell, Cell), Vec<usize>> = HashMap::new();
        for &i in order {
            if let [(t, end)] = self.ties[i][..]
                && let (other, mine, Rel::Edge(a, b)) = t.seen(end)
            {
                fans.entry((other, a, b, self.sizes[i], self.cells[mine])).or_default().push(i);
            }
        }
        for ((_, side, ..), mut fan) in fans {
            fan.sort_unstable();
            let mut places: Vec<Cell> = fan.iter().filter_map(|&i| self.places[i]).collect();
            places.sort_unstable_by_key(|p| if side.across() { [p[1], p[0]] } else { *p });
            for (i, p) in fan.into_iter().zip(places) {
                self.put(i, p);
            }
        }
    }
}

/// The cells a line between two nodes runs through, straight or with the one bend their sides ask
/// for; none when they sit where it can't.
fn between(rel: Rel, a: Cell, b: Cell) -> impl Iterator<Item = Cell> {
    let corner = match rel {
        Rel::Edge(theirs, mine) if theirs.facing(mine) => (split(minus(b, a), theirs).1 == 0).then_some(b),
        Rel::Edge(theirs, mine) if theirs != mine => {
            let d = minus(b, a);
            (split(d, theirs).0 > 0 && split(d, opposite(mine)).0 > 0).then_some(if theirs.across() { [b[0], a[1]] } else { [a[0], b[1]] })
        }
        _ => None,
    };
    let run = |from: Cell, to: Cell| {
        let d = minus(to, from);
        (1..=d[0].abs().max(d[1].abs())).map(move |k| [from[0] + d[0].signum() * k, from[1] + d[1].signum() * k])
    };
    corner.into_iter().flat_map(move |c| run(a, c).chain(run(c, b))).filter(move |&c| c != b)
}

/// `cells` without the rows and columns nothing stands in, from the top left.
fn compact(d: &Architecture, mut cells: Vec<Cell>) -> Cells {
    let mut size = [0, 0];
    for axis in 0..2 {
        let mut used: Vec<i32> = cells.iter().map(|c| c[axis]).collect();
        used.sort_unstable();
        used.dedup();
        for c in &mut cells {
            c[axis] = used.partition_point(|&u| u < c[axis]) as i32;
        }
        size[axis] = used.len();
    }
    let mut groups = vec![[i32::MAX, i32::MAX, i32::MIN, i32::MIN]; d.groups.len()];
    for (n, c) in cells.iter().enumerate() {
        for g in d.around(d.nodes[n].group) {
            let b = groups[g];
            groups[g] = [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[0]), b[3].max(c[1])];
        }
    }
    Cells { nodes: cells, groups, size }
}

fn plus(a: Cell, b: Cell) -> Cell {
    [a[0] + b[0], a[1] + b[1]]
}

fn minus(a: Cell, b: Cell) -> Cell {
    [a[0] - b[0], a[1] - b[1]]
}
