//! Architecture diagrams (`architecture-beta`, `architecture`): services drawn as an icon over
//! their title, in groups, joined by edges that name the side of the service they leave and meet
//! (`db:L -- R:server` puts `db` right of `server`), with junctions where edges split.
//!
//! [`grid`] gives every service a cell from those sides, [`route`] runs the edges between the
//! cells, and [`draw`] sizes the grid and draws it.

mod draw;
mod grid;
mod icons;
mod route;

use std::collections::HashMap;

pub(crate) use draw::draw;
use icons::Icon;

use crate::error::{ParseFail, Skipped, SourceLine};
use crate::{Cur, MAX_DEPTH, clean, clean_quoted, parse_title_rest, word};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    /// The step out of this side, down the screen being positive.
    fn dir(self) -> [i32; 2] {
        match self {
            Side::Left => [-1, 0],
            Side::Right => [1, 0],
            Side::Top => [0, -1],
            Side::Bottom => [0, 1],
        }
    }

    fn across(self) -> bool {
        matches!(self, Side::Left | Side::Right)
    }

    fn facing(self, other: Side) -> bool {
        self != other && self.across() == other.across()
    }
}

#[derive(Debug)]
enum NodeKind {
    /// `badge` is quoted text drawn in place of an icon.
    Service { icon: Option<Icon>, badge: Option<String>, title: String },
    Junction,
    /// Holds the place of a group with nothing in it yet.
    Empty,
}

#[derive(Debug)]
struct Node {
    id: String,
    kind: NodeKind,
    group: Option<usize>,
}

#[derive(Debug)]
struct Group {
    id: String,
    icon: Option<Icon>,
    title: String,
    parent: Option<usize>,
}

/// Where an edge ends: on `side` of `node`, or with `group`, on that side of the group's border
/// level with `node`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct End {
    node: usize,
    side: Side,
    group: Option<usize>,
}

#[derive(Debug)]
struct Link {
    ends: [End; 2],
    arrows: [bool; 2],
    label: Option<String>,
}

/// `align row a b c` or `align column a b c`.
#[derive(Debug)]
struct Align {
    row: bool,
    members: Vec<usize>,
}

#[derive(Debug, Default)]
pub(crate) struct Architecture {
    pub title: Option<String>,
    nodes: Vec<Node>,
    groups: Vec<Group>,
    links: Vec<Link>,
    aligns: Vec<Align>,
}

impl Architecture {
    /// The groups around `group`, itself included, innermost first.
    fn around(&self, group: Option<usize>) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(group, |&g| self.groups[g].parent)
    }

    fn holds(&self, group: usize, node: usize) -> bool {
        self.around(self.nodes[node].group).any(|g| g == group)
    }
}

/// An edge as written, before its ends are known to exist.
struct Written {
    ids: [String; 2],
    sides: [Side; 2],
    on_group: [bool; 2],
    arrows: [bool; 2],
    label: Option<String>,
    line: usize,
}

#[derive(Default)]
struct Parser {
    d: Architecture,
    /// Each node's and group's `in`, read once every group is known.
    node_in: Vec<Option<String>>,
    group_in: Vec<Option<String>>,
    links: Vec<Written>,
    aligns: Vec<(bool, Vec<String>)>,
    ids: HashMap<String, Named>,
    items: usize,
}

#[derive(Clone, Copy)]
enum Named {
    Node(usize),
    Group(usize),
}

pub(crate) fn parse(header: SourceLine<'_>, body: &[SourceLine<'_>], max_items: usize) -> Result<Architecture, ParseFail> {
    let mut p = Parser::default();
    let mut skipped = Skipped::default();
    let mut describing = false;
    for line in std::iter::once(&header).chain(body) {
        let s = line.text.trim();
        if describing {
            describing = !s.contains('}');
            continue;
        }
        if s.is_empty() || s.starts_with("accTitle") {
            continue;
        }
        if let Some(rest) = s.strip_prefix("accDescr") {
            describing = rest.trim_start().starts_with('{') && !rest.contains('}');
            continue;
        }
        if p.statement(s, line.line).is_none() {
            skipped.record(line.line, s);
        }
        if p.items > max_items {
            return Err(ParseFail::ItemLimit { limit: max_items, kind: "items" });
        }
    }
    p.finish(skipped)
}

impl Parser {
    fn statement(&mut self, s: &str, line: usize) -> Option<()> {
        if word(s, "title").is_some() {
            self.d.title = parse_title_rest(s);
            return Some(());
        }
        if let Some(rest) = word(s, "align") {
            return self.align(rest);
        }
        let mut c = Cur::new(s);
        let first = ident(&mut c)?;
        let spaced = c.peek().is_some_and(char::is_whitespace);
        c.skip_ws();
        match first.as_str() {
            "service" if spaced && c.peek() != Some(':') => {
                let id = ident(&mut c)?;
                let (icon, badge) = icon(&mut c)?;
                let title = title(&mut c)?;
                let group = parent(&mut c)?;
                self.name(&id, Named::Node(self.d.nodes.len()))?;
                self.d.nodes.push(Node { id, kind: NodeKind::Service { icon, badge, title }, group: None });
                self.node_in.push(group);
            }
            "junction" if spaced && c.peek() != Some(':') => {
                let id = ident(&mut c)?;
                let group = parent(&mut c)?;
                self.name(&id, Named::Node(self.d.nodes.len()))?;
                self.d.nodes.push(Node { id, kind: NodeKind::Junction, group: None });
                self.node_in.push(group);
            }
            "group" if spaced && c.peek() != Some(':') => {
                let id = ident(&mut c)?;
                let (icon, _) = icon(&mut c)?;
                let title = title(&mut c)?;
                let parent = parent(&mut c)?;
                self.name(&id, Named::Group(self.d.groups.len()))?;
                self.d.groups.push(Group { id, icon, title, parent: None });
                self.group_in.push(parent);
            }
            _ => {
                let link = edge(&mut c, first, line)?;
                self.items += 1;
                self.links.push(link);
            }
        }
        Some(())
    }

    /// Takes `id` for `named`; `None` when something else already has it.
    fn name(&mut self, id: &str, named: Named) -> Option<()> {
        if self.ids.contains_key(id) {
            return None;
        }
        self.ids.insert(id.to_owned(), named);
        self.items += 1;
        Some(())
    }

    fn align(&mut self, rest: &str) -> Option<()> {
        let (row, members) = match (word(rest, "row"), word(rest, "column")) {
            (Some(m), _) => (true, m),
            (_, Some(m)) => (false, m),
            _ => return None,
        };
        let members: Vec<String> = members.split_whitespace().take_while(|m| !m.starts_with("%%")).map(str::to_owned).collect();
        if members.len() < 2 {
            return None;
        }
        self.items += members.len() - 1;
        self.aligns.push((row, members));
        Some(())
    }

    fn finish(self, mut skipped: Skipped) -> Result<Architecture, ParseFail> {
        let Parser { mut d, node_in, group_in, links, aligns, ids, .. } = self;
        let group = |id: &Option<String>| match id.as_ref().and_then(|id| ids.get(id)) {
            Some(Named::Group(g)) => Some(*g),
            _ => None,
        };
        for (g, id) in group_in.iter().enumerate() {
            // A group inside itself stays at the top.
            d.groups[g].parent = group(id).filter(|&p| d.around(Some(p)).all(|a| a != g));
        }
        if (0..d.groups.len()).any(|g| d.around(Some(g)).nth(MAX_DEPTH).is_some()) {
            return Err(ParseFail::DepthLimit(MAX_DEPTH));
        }
        for (n, id) in node_in.iter().enumerate() {
            d.nodes[n].group = group(id);
        }
        let mut filled = vec![false; d.groups.len()];
        for n in 0..d.nodes.len() {
            for g in d.around(d.nodes[n].group) {
                filled[g] = true;
            }
        }
        for (g, filled) in filled.into_iter().enumerate() {
            if !filled && d.groups.iter().all(|c| c.parent != Some(g)) {
                d.nodes.push(Node { id: String::new(), kind: NodeKind::Empty, group: Some(g) });
            }
        }
        for w in links {
            let Some(ends) = ends(&d, &ids, &w) else {
                skipped.record(w.line, &format!("{} -- {}", w.ids[0], w.ids[1]));
                continue;
            };
            d.links.push(Link { ends, arrows: w.arrows, label: w.label });
        }
        for (row, members) in aligns {
            let members = members.iter().filter_map(|m| if let Some(Named::Node(n)) = ids.get(m) { Some(*n) } else { None }).collect();
            d.aligns.push(Align { row, members });
        }
        if d.nodes.is_empty() { Err(skipped.into_no_items()) } else { Ok(d) }
    }
}

/// The two places `w` joins; `None` when either names nothing, or it runs from a thing into itself.
fn ends(d: &Architecture, ids: &HashMap<String, Named>, w: &Written) -> Option<[End; 2]> {
    let named = [ids.get(&w.ids[0])?, ids.get(&w.ids[1])?];
    let node = |n: &Named| match *n {
        Named::Node(n) => Some(n),
        // An edge written to a group itself meets its border level with its first member.
        Named::Group(g) => (0..d.nodes.len()).find(|&n| d.holds(g, n)),
    };
    let nodes = [node(named[0])?, node(named[1])?];
    let mut out = [0, 1].map(|i| {
        let group = match *named[i] {
            Named::Group(g) => Some(g),
            Named::Node(n) => d.nodes[n].group.filter(|_| w.on_group[i]),
        };
        End { node: nodes[i], side: w.sides[i], group }
    });
    for i in 0..2 {
        // A border both ends are inside isn't between them.
        let inside = out[i].group.is_some_and(|g| d.holds(g, nodes[1 - i]));
        if inside {
            if matches!(named[i], Named::Group(_)) {
                return None;
            }
            out[i].group = None;
        }
    }
    (out[0] != out[1]).then_some(out)
}

/// Letters, digits, `_` and inner `-`, as an edge's `--` may follow with no space.
fn ident(c: &mut Cur) -> Option<String> {
    let rest = c.rest();
    let end = rest.find(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '-')).unwrap_or(rest.len());
    let id = rest[..end].trim_end_matches('-');
    if id.is_empty() || id.starts_with('-') {
        return None;
    }
    c.i += id.len();
    Some(id.to_owned())
}

/// `(name)`, or `"text"` drawn in an icon's place.
fn icon(c: &mut Cur) -> Option<(Option<Icon>, Option<String>)> {
    c.skip_ws();
    let bracketed = c.eat("(");
    if bracketed {
        c.skip_ws();
    }
    let out = match c.peek() {
        Some(q @ ('"' | '\'')) => (None, Some(quoted(c, q)?).filter(|t| !t.trim().is_empty())),
        _ if bracketed => {
            let name = &c.rest()[..c.rest().find(')')?];
            c.i += name.len();
            (Icon::named(name), None)
        }
        _ => (None, None),
    };
    if bracketed {
        c.skip_ws();
        c.eat(")").then_some(())?;
    }
    Some(out)
}

/// `[Title]` or `["Title"]`; empty when there is none.
fn title(c: &mut Cur) -> Option<String> {
    c.skip_ws();
    if !c.eat("[") {
        return Some(String::new());
    }
    let from = c.i;
    c.skip_ws();
    if let Some(q @ ('"' | '\'')) = c.peek()
        && let Some(text) = quoted(c, q)
    {
        c.skip_ws();
        if c.eat("]") {
            return Some(text);
        }
    }
    c.i = from;
    let text = &c.rest()[..c.rest().find(']')?];
    c.i += text.len() + 1;
    Some(clean_quoted(text))
}

/// Text between two `q`s, with `\` before one inside it.
fn quoted(c: &mut Cur, q: char) -> Option<String> {
    c.bump();
    let mut out = String::new();
    loop {
        let ch = c.peek()?;
        c.bump();
        match ch {
            '\\' if c.peek().is_some_and(|n| n == q || n == '\\') => {
                out.extend(c.peek());
                c.bump();
            }
            _ if ch == q => return Some(clean(&out)),
            _ => out.push(ch),
        }
    }
}

/// The rest of a declaration: `in group`, or nothing.
fn parent(c: &mut Cur) -> Option<Option<String>> {
    c.skip_ws();
    if ended(c) {
        return Some(None);
    }
    if ident(c)? != "in" {
        return None;
    }
    c.skip_ws();
    let id = ident(c)?;
    ended(c).then_some(Some(id))
}

/// Whether nothing but a comment is left.
fn ended(c: &mut Cur) -> bool {
    c.skip_ws();
    c.done() || c.rest().starts_with("%%")
}

/// `{group}:R <-[label]-> L:b{group}`, after the first id.
fn edge(c: &mut Cur, from: String, line: usize) -> Option<Written> {
    let from_group = on_group(c);
    c.eat(":").then_some(())?;
    let from_side = side(c)?;
    let start = arrow(c);
    let label = if c.eat("--") {
        None
    } else {
        c.eat("-").then_some(())?;
        c.skip_ws();
        (c.peek() == Some('[')).then_some(())?;
        let label = title(c)?;
        c.skip_ws();
        c.eat("-").then_some(())?;
        Some(label).filter(|l| !l.trim().is_empty())
    };
    let end = arrow(c);
    let to_side = side(c)?;
    c.skip_ws();
    c.eat(":").then_some(())?;
    c.skip_ws();
    let to = ident(c)?;
    let to_group = on_group(c);
    ended(c).then_some(Written { ids: [from, to], sides: [from_side, to_side], on_group: [from_group, to_group], arrows: [start, end], label, line })
}

fn on_group(c: &mut Cur) -> bool {
    c.skip_ws();
    let on = c.eat("{group}");
    c.skip_ws();
    on
}

fn side(c: &mut Cur) -> Option<Side> {
    c.skip_ws();
    let side = match c.peek()? {
        'L' => Side::Left,
        'R' => Side::Right,
        'T' => Side::Top,
        'B' => Side::Bottom,
        _ => return None,
    };
    c.bump();
    Some(side)
}

/// Either head reads at either end, as Mermaid takes them.
fn arrow(c: &mut Cur) -> bool {
    c.skip_ws();
    let head = c.eat("<") || c.eat(">");
    c.skip_ws();
    head
}

#[cfg(test)]
#[path = "architecture/tests.rs"]
mod tests;
