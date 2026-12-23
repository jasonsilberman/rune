//! Native ```` ```mermaid ```` diagrams: flowcharts, sequence, state, class and
//! entity-relationship diagrams, gantt and pie charts, mindmaps, timelines, user journeys, git
//! graphs, quadrant and XY charts, sankey, block, requirement, C4 and architecture diagrams, parsed
//! and laid out in Rust into a [`Scene`] of shapes and labels a renderer draws in its own graphics, so they
//! theme with the app and stay crisp at any scale. No JavaScript, web view, network or UI: the
//! renderer measures the labels ([`Text`]) in the fonts it draws them with.
//!
//! **Flowcharts** (`graph` or `flowchart`, directions `TD`/`TB`/`BT`/`LR`/`RL`): node shapes
//! `[rect]`, `(rounded)`, `([stadium])`, `[[subroutine]]`, `[(cylinder)]`, `((circle))`,
//! `(((double circle)))`, `>asymmetric]`, `{diamond}`, `{{hexagon}}`, `[/lean right/]`,
//! `[\lean left\]`, `[/trapezoid\]`, `[\inverted trapezoid/]`, and every v11
//! `@{ shape: …, label: … }` name and alias (documents, stacked shapes, cylinders, braces,
//! markers, bang, cloud and the rest; icons and images draw as their frame); edge ids
//! (`A e1@--> B`, with `e1@{ … }` settings read and left out); links `-->`, `---`, `-.->`, `==>`, `~~~`, `<-->`, `--o`, `--x`,
//! longer forms for longer links, labels as `-- text -->`, `-- "text" -->` or `-->|text|`; chains
//! (`A --> B --> C`), `&` groups, quoted labels, `<br>` and `\n` breaks, nested `subgraph … end`
//! (including edges to/from subgraph ids), node tints from `style`/`classDef`/`class`/`:::class`,
//! and edge tints from `linkStyle`.
//!
//! **Sequence diagrams** (`sequenceDiagram`): `participant` and `actor` with `as` aliases;
//! `box` participant column groups; `rect` highlight bands; messages `->`, `-->`, `->>`, `-->>`,
//! `-x`, `--x`, `-)`, `--)`, `<<->>` and `<<-->>`, with `+`/`-` activation; `activate` and
//! `deactivate`; `Note left of|right of|over A[,B]`; `autonumber [start [step]]` and
//! `autonumber off`; `create` and `destroy`; v11 participant types (`@{ "type": "database" }`:
//! boundary, control, entity, database, collections, queue); and `loop`, `alt`/`else`, `opt`,
//! `par`/`and`, `critical`/`option` and `break` frames.
//!
//! **State diagrams** (`stateDiagram` or `stateDiagram-v2`): `direction TB|BT|LR|RL`, `[*]`
//! start and end pseudostates, `state "Label" as id`, `state id <<choice>>` (`<<fork>>`,
//! `<<join>>`), `id : description`, transitions `A --> B : label`, composite `state Name { … }`
//! with `--` concurrent regions, and `note left of|right of` notes, on one line or up to `end note`.
//!
//! **Class diagrams** (`classDiagram`): `class Name { +field \n +method() }`, `Name : +member`,
//! `<<trait>>` / `<<enum>>` stereotypes, `namespace Name { … }`, and UML relationships `<|--`,
//! `*--`, `o--`, `-->`, `..>`, `..|>`, `--` and `..` with labels and cardinalities.
//!
//! **Entity-relationship diagrams** (`erDiagram`): entities with `{ type name PK, FK "comment" }`
//! attribute tables, `name["Alias"]` and quoted names, relationships in crow's-foot notation
//! (`||`, `|o`, `}|`, `}o` either side of `--` or `..`, or worded: `only one to zero or more`,
//! `optionally to`) with labels, `direction`, and `classDef`/`class`/`style` tints.
//!
//! **Gantt charts** (`gantt`): `dateFormat` (dayjs tokens), `axisFormat` (d3 `%` codes),
//! `tickInterval`, `section`s, tasks `Name :[done|active|crit|milestone|vert,] [id,] [start,]
//! end` with dates, durations (`3d`, `1w`, `12h`), `after a b` and `until a`, `excludes`
//! (weekends, weekdays, dates; `weekend friday`) and `inclusiveEndDates`. Times have no zone,
//! and there is no today marker, so a chart draws the same anywhere.
//!
//! **Pie charts** (`pie`): `showData`, `title`, and `"Label" : value` slices.
//!
//! **Mindmaps** (`mindmap`): nesting by indentation from one root, node shapes `[square]`,
//! `(rounded)`, `((circle))`, `))bang((`, `)cloud(` and `{{hexagon}}`, with `::icon(…)` and
//! `:::class` read and left out. Branches split to either side of the root, each in its colour.
//!
//! **Timelines** (`timeline`, `timeline TD`): `title`, `section`s, and `period : event : event`
//! with `: event` continuation lines. Periods that don't fit across run top to bottom.
//!
//! **User journeys** (`journey`): `title`, `section`s, and `Task: score: actor, actor` tasks, with a
//! face for each score from 1 to 5 and a legend of actors.
//!
//! **Git graphs** (`gitGraph`, `gitGraph TB:`, `gitGraph BT:`): `commit` with `id`, `tag` and
//! `type: NORMAL | REVERSE | HIGHLIGHT`, `branch` (with `order`), `checkout`/`switch`, `merge` and
//! `cherry-pick`. Commits without an `id` are unlabelled.
//!
//! **Quadrant charts** (`quadrantChart`): `title`, `x-axis`/`y-axis` with `low --> high` ends,
//! `quadrant-1` to `quadrant-4`, and `Name: [x, y]` points with `radius`, `color`, `stroke-color`
//! and `stroke-width`, inline or from `classDef` and `:::class`.
//!
//! **XY charts** (`xychart-beta`, `xychart-beta horizontal`): `title`, `x-axis` as `[categories]`
//! or `min --> max`, `y-axis "title" min --> max`, and `bar` and `line` series (optionally named,
//! with a legend). Without a y range the axis rounds out from the data and takes in zero.
//!
//! **Sankey diagrams** (`sankey-beta`): `source,target,value` CSV rows with quoted fields. Nodes
//! sit in columns by their longest path, sinks last, joined by bands as thick as their flow.
//!
//! **Block diagrams** (`block-beta`): `columns n`, blocks with the flowchart shapes, `id:n` spans,
//! `space[:n]`, nested `block[:id[:n]] … end` groups, block arrows `id<["label"]>(right|left|up|down|x|y)`,
//! edges with labels, and `style`/`classDef`/`class`. Blocks fill rows left to right and wrap.
//!
//! **Requirement diagrams** (`requirementDiagram`): `requirement` (and the functional, interface,
//! performance, physical and design-constraint kinds) and `element` blocks with their fields,
//! `a - satisfies -> b` and `b <- copies - a` relationships of the seven kinds, `direction`, and
//! `style`/`classDef`/`class`/`:::class`.
//!
//! **C4 diagrams** (`C4Context`, `C4Container`, `C4Component`, `C4Dynamic`, `C4Deployment`):
//! `Person`, `System`, `Container` and `Component` with their `Db`, `Queue` and `_Ext` forms;
//! `Boundary`, `Enterprise_Boundary`, `System_Boundary`, `Container_Boundary` and
//! `Deployment_Node`/`Node` frames, nested; `Rel`, `BiRel`, `Rel_Back`, the `Rel_U`/`D`/`L`/`R`
//! forms and `RelIndex`, with technology, numbered in `C4Dynamic`. Style and layout updates are
//! read and left out.
//!
//! **Architecture diagrams** (`architecture-beta`, `architecture`): `group id(icon)[Title] in parent`,
//! `service id(icon)[Title] in parent` (or `service id "text"[Title]`), `junction id in parent`,
//! `a:R <--> L:b` edges between the sides `L`, `R`, `T` and `B` with either arrowhead or none, a
//! `-[label]-` and `{group}` after an end that stops on its group's border, and `align row` and
//! `align column`. Services sit on a grid where those sides put them. Icons are drawn here:
//! Mermaid's `cloud`, `database`, `disk`, `internet` and `server`, and user, phone, desktop, queue,
//! lock, function, bucket, container, gateway, mail, chart, search and gear under their common
//! names, also behind an icon pack's prefix (`logos:aws-s3`). Any other name draws an empty square.
//!
//! **Leniency.** A statement that doesn't read is skipped and the rest still draws; a shape opener
//! without its closer (`B[/items split view]`) is a plain rectangle holding the text as written;
//! blocks left open close at the end. [`render`] returns `None`, so callers can show the source,
//! only for a diagram type it doesn't know (kanban, packet, …), when nothing reads,
//! or past the size bounds (400 items by default — configurable up to 1,500 via
//! [`DiagramStyle::max_items`] — and nesting 8 deep).
//!
//! **Streaming.** Each node, edge, participant, message and frame is a [`Piece`] of its own, keyed
//! by what it is (a flowchart node by its id), so a renderer can bring each new one in on its own
//! and glide the rest. While it streams the diagram only grows: [`lay_out_growing`] holds each
//! build to the last one's ranks, order and places, so nothing doubles back and no gap closes.

#![forbid(unsafe_code)]

mod canvas;
mod chart;
mod error;
mod graph;
mod layout;
mod sequence;
mod sheet;
mod text;

use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;

pub use rune_core::{Color, LineCap, Shape, TextStyle};
use rune_core::color::{srgb_decode, srgb_encode};
use rune_core::{oklch, oklcha, tok};

pub use canvas::code::{Code, mono_size};
pub use canvas::hover::{Hover, Spot};
pub use canvas::parts::{Kind, LabelKey, Piece};
pub use canvas::{CARD_PAD, Label, Op, Scene, TITLE_GAP, title_font};
pub use layout::steady::Memory;
pub use text::{Align, Lines, Text};
pub(crate) use sheet::{EdgeStyle, NodeStyle, StyleSheet, adapt_fill, adapt_stroke, oklab_mix, parse_color_spec, parse_edge_style_props, parse_px, parse_style_props};
use error::SourceLine;
pub use error::MermaidError;

/// Colours and type a diagram draws with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiagramStyle {
    pub text: Color,
    pub muted: Color,
    pub surface: Color,
    pub surface_border: Color,
    pub node_fill: Color,
    pub node_border: Color,
    pub line: Color,
    pub cluster_fill: Color,
    pub note_fill: Color,
    pub note_border: Color,
    pub font: TextStyle,
    pub max_width: f32,
    /// Set with [`Self::min_scale`].
    min_scale: f32,
    /// Set with [`Self::max_items`].
    max_items: usize,
    /// Set with [`Self::turns`].
    turns: bool,
}

impl Hash for DiagramStyle {
    fn hash<H: Hasher>(&self, state: &mut H) {
        [
            self.text,
            self.muted,
            self.surface,
            self.surface_border,
            self.node_fill,
            self.node_border,
            self.line,
            self.cluster_fill,
            self.note_fill,
            self.note_border,
        ]
        .hash(state);
        self.font.hash(state);
        let bits = if self.max_width == 0.0 { 0 } else if self.max_width.is_nan() { f32::NAN.to_bits() } else { self.max_width.to_bits() };
        bits.hash(state);
        self.min_scale.to_bits().hash(state);
        self.max_items.hash(state);
        self.turns.hash(state);
    }
}

impl DiagramStyle {
    /// How much wider than [`Self::room`] the card is.
    pub const MARGIN: f32 = 2.0 * CARD_PAD + 2.0;

    /// Neutral light or dark colours derived from Rune's core tokens.
    pub fn neutral(dark: bool) -> Self {
        let t = tok::theme(dark);
        Self {
            text: t.text,
            muted: t.text_secondary,
            surface: t.bg,
            surface_border: t.separator,
            node_fill: t.card,
            node_border: t.text.alpha(if dark { 0.16 } else { 0.18 }),
            line: t.text.alpha(0.5),
            cluster_fill: t.text.alpha(if dark { 0.035 } else { 0.03 }),
            note_fill: oklcha(if dark { 0.3 } else { 0.95 }, 0.04, 80.0, 1.0),
            note_border: oklch(if dark { 0.4 } else { 0.85 }, 0.08, 80.0),
            font: TextStyle::new(13.0, 400.0).lh(18.0),
            max_width: 680.0,
            min_scale: 0.75,
            max_items: MAX_ITEMS,
            turns: true,
        }
    }

    /// The widest a diagram's drawing can be for its card to fit [`Self::max_width`].
    pub fn room(&self) -> f32 {
        self.max_width - Self::MARGIN
    }

    /// Equal exactly where the hash is: a NaN width matches itself, and scales compare by bits.
    pub fn same(&self, other: &Self) -> bool {
        let width = |w: f32| if w == 0.0 { 0 } else if w.is_nan() { f32::NAN.to_bits() } else { w.to_bits() };
        let rest = |s: &Self| Self { max_width: 0.0, min_scale: 0.0, ..*s };
        rest(self) == rest(other) && width(self.max_width) == width(other.max_width) && self.min_scale.to_bits() == other.min_scale.to_bits()
    }

    /// The least a diagram wider than [`Self::max_width`] shrinks to (0.75 by default, so its
    /// text stays readable). Past it,
    /// the card shows the middle and fades out at its sides. `0.0` always fits the whole
    /// diagram in.
    pub fn min_scale(mut self, k: f32) -> Self {
        self.min_scale = k.clamp(0.0, 1.0);
        self
    }

    /// Maximum parsed items (such as nodes, edges and subgraphs) before rendering falls back to
    /// `None` (400 by default, clamped to `1..=1_500`). Diagram directives cannot raise this cap.
    ///
    /// ```no_run
    /// # use rune_diagram::DiagramStyle;
    /// let style = DiagramStyle::neutral(false).max_items(1_000);
    /// # let _ = style;
    /// ```
    pub fn max_items(mut self, limit: usize) -> Self {
        self.max_items = limit.clamp(1, MAX_ITEMS_CEILING);
        self
    }

    /// Whether a horizontal flowchart too wide for [`Self::max_width`] is drawn top-down instead
    /// of shrinking (`true` by default). `false` keeps the direction its author wrote.
    pub fn turns(mut self, on: bool) -> Self {
        self.turns = on;
        self
    }
}

/// Whether `src` parses as a supported diagram under the default item limit (400).
pub fn supported(src: &str) -> bool {
    parse(src).is_some()
}

/// Whether `src` parses as a supported diagram under `style`'s settings (such as
/// [`DiagramStyle::max_items`]).
///
/// ```no_run
/// # use rune_diagram::{DiagramStyle, supported_with};
/// let style = DiagramStyle::neutral(false).max_items(1_000);
/// let _ok = supported_with("flowchart TD\n  A --> B", &style);
/// ```
pub fn supported_with(src: &str, style: &DiagramStyle) -> bool {
    parse_with(src, style.max_items).is_some()
}

pub(crate) enum Diagram {
    Flowchart(graph::flowchart::Flowchart),
    Sequence(sequence::Sequence),
    State(graph::state::StateDiagram),
    Class(graph::class::ClassDiagram),
    Er(graph::er::ErDiagram),
    Gantt(chart::gantt::Gantt),
    Pie(chart::pie::Pie),
    Mindmap(chart::mindmap::Mindmap),
    Timeline(chart::timeline::Timeline),
    Journey(chart::journey::Journey),
    Git(chart::git::GitGraph),
    Quadrant(chart::quadrant::Quadrant),
    XyChart(chart::xychart::XyChart),
    Sankey(chart::sankey::Sankey),
    Block(graph::block::BlockDiagram),
    Requirement(graph::requirement::Requirements),
    C4(graph::c4::C4),
    Architecture(graph::architecture::Architecture),
}

pub(crate) struct Parsed {
    pub kind: String,
    pub title: Option<String>,
    pub diagram: Diagram,
}

/// Default item cap: diagrams bigger than this are left as source unless a caller opts in via
/// [`DiagramStyle::max_items`].
pub(crate) const MAX_ITEMS: usize = 400;

/// Hard upper bound for [`DiagramStyle::max_items`] so synchronous UI-thread layout stays bounded
/// (chosen from `--profile perf` measurements of chains, dense DAGs, long chords and nested
/// subgraphs alongside [`MAX_DEPTH`] and `MAX_DUMMIES`).
pub const MAX_ITEMS_CEILING: usize = 1_500;

/// How deep subgraphs, composite states, frames and other blocks may nest.
pub const MAX_DEPTH: usize = 8;

/// Whether `src`, the complete lines of a diagram still arriving, may draw once more arrive: it
/// has no header yet (only blank lines, comments or front matter), or its header names a type
/// this crate draws.
pub fn may_draw(src: &str) -> bool {
    let (_, mut lines) = cleaned(src);
    lines.next().is_none_or(|header| KINDS.contains(&header.text.split_once(|c: char| c.is_whitespace() || c == ';').map_or(header.text, |h| h.0)))
}

/// Every diagram type [`parse`] reads, by its header's first word.
const KINDS: &[&str] = &[
    "graph", "flowchart", "sequenceDiagram", "stateDiagram", "stateDiagram-v2", "classDiagram", "erDiagram", "gantt", "pie",
    "mindmap", "timeline", "journey", "gitGraph", "gitGraph:", "quadrantChart", "xychart-beta", "xychart", "sankey-beta",
    "sankey", "block-beta", "block", "requirementDiagram", "C4Context", "C4Container", "C4Component", "C4Dynamic",
    "C4Deployment", "architecture-beta", "architecture",
];

/// `src`'s front-matter title, and its lines with their line numbers and indents, without
/// comments, directives and front matter.
fn cleaned(src: &str) -> (Option<String>, impl Iterator<Item = SourceLine<'_>>) {
    let mut in_directive = false;
    let mut lines = src.lines().enumerate().filter_map(move |(idx, raw)| {
        let line = raw.trim();
        let (indent, text) = if in_directive || line.starts_with("%%{") {
            let Some((_, rest)) = line.split_once("}%%") else {
                in_directive = true;
                return None;
            };
            in_directive = false;
            (0, rest.trim())
        } else {
            // Mindmaps nest by indentation.
            (raw.len() - raw.trim_start().len(), line)
        };
        (!text.is_empty() && !text.starts_with("%%")).then_some(SourceLine { line: idx + 1, indent, text })
    }).peekable();
    let mut fm_title = None;
    // A front-matter block (`---` … `---`) may carry `title: …` and config.
    if lines.peek().map(|l| l.text) == Some("---") {
        lines.next();
        for l in lines.by_ref() {
            if l.text == "---" {
                break;
            }
            if let Some(rest) = l.text.strip_prefix("title:") {
                let t = clean_quoted(rest);
                if !t.is_empty() {
                    fm_title = Some(t);
                }
            }
        }
    }
    (fm_title, lines)
}

pub(crate) fn parse(src: &str) -> Option<Parsed> {
    parse_with(src, MAX_ITEMS)
}

pub(crate) fn parse_with(src: &str, max_items: usize) -> Option<Parsed> {
    try_parse_with(src, max_items).ok()
}

pub(crate) fn try_parse_with(src: &str, max_items: usize) -> Result<Parsed, MermaidError> {
    // Defensive: a bug in a parser must cost a diagram, not the app. Search asks whether a fence
    // draws without laying it out, and so outside the layout's own guard, where a panic would
    // escape into `find`. The `?` carries the barrier's error (a panic) out; its `Ok` is the
    // parse's own result.
    guarded(|| parse_inner(src, max_items))?
}

/// Runs `f`, turning a panic into [`MermaidError::InternalError`].
fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, MermaidError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| MermaidError::InternalError)
}

fn parse_inner(src: &str, max_items: usize) -> Result<Parsed, MermaidError> {
    let max_items = max_items.clamp(1, MAX_ITEMS_CEILING);
    let (fm_title, mut lines) = cleaned(src);
    let Some(header_line) = lines.next() else {
        return Err(MermaidError::Empty);
    };
    let (kind, rest) = header_line.text.split_once(|c: char| c.is_whitespace() || c == ';').unwrap_or((header_line.text, ""));
    let header = SourceLine { line: header_line.line, indent: 0, text: rest };
    let body: Vec<SourceLine<'_>> = lines.collect();
    let res = match kind {
        "graph" | "flowchart" => graph::flowchart::parse(header, &body, max_items).map(|f| (f.title.clone(), Diagram::Flowchart(f))),
        "sequenceDiagram" => sequence::parse(header, &body, max_items).map(|s| (s.title.clone(), Diagram::Sequence(s))),
        "stateDiagram" | "stateDiagram-v2" => graph::state::parse(header, &body, max_items).map(|s| (s.title.clone(), Diagram::State(s))),
        "classDiagram" => graph::class::parse(header, &body, max_items).map(|c| (c.title.clone(), Diagram::Class(c))),
        "erDiagram" => graph::er::parse(header, &body, max_items).map(|e| (e.title.clone(), Diagram::Er(e))),
        "gantt" => chart::gantt::parse(header, &body, max_items).map(|g| (g.title.clone(), Diagram::Gantt(g))),
        "pie" => chart::pie::parse(header, &body, max_items).map(|p| (p.title.clone(), Diagram::Pie(p))),
        "mindmap" => chart::mindmap::parse(&body, max_items).map(|m| (None, Diagram::Mindmap(m))),
        "timeline" => chart::timeline::parse(rest, &body, max_items).map(|t| (t.title.clone(), Diagram::Timeline(t))),
        "journey" => chart::journey::parse(&body, max_items).map(|j| (j.title.clone(), Diagram::Journey(j))),
        "gitGraph" | "gitGraph:" => chart::git::parse(rest, &body, max_items).map(|g| (None, Diagram::Git(g))),
        "quadrantChart" => chart::quadrant::parse(&body, max_items).map(|q| (q.title.clone(), Diagram::Quadrant(q))),
        "xychart-beta" | "xychart" => chart::xychart::parse(rest, &body, max_items).map(|x| (x.title.clone(), Diagram::XyChart(x))),
        "sankey-beta" | "sankey" => chart::sankey::parse(&body, max_items).map(|s| (None, Diagram::Sankey(s))),
        "block-beta" | "block" => graph::block::parse(&body, max_items).map(|b| (None, Diagram::Block(b))),
        "requirementDiagram" => graph::requirement::parse(&body, max_items).map(|r| (None, Diagram::Requirement(r))),
        "C4Context" | "C4Container" | "C4Component" | "C4Dynamic" | "C4Deployment" => {
            graph::c4::parse(kind, &body, max_items).map(|c| (c.title.clone(), Diagram::C4(c)))
        }
        "architecture-beta" | "architecture" => graph::architecture::parse(header, &body, max_items).map(|a| (a.title.clone(), Diagram::Architecture(a))),
        _ => return Err(MermaidError::UnsupportedDiagram { header: kind.to_owned() }),
    };
    let (body_title, diagram) = res.map_err(|fail| fail.into_error(kind))?;
    Ok(Parsed { kind: kind.to_owned(), title: body_title.or(fm_title), diagram })
}

/// `color` as `0xRRGGBBAA` in sRGB, for a renderer across a language boundary.
pub fn to_rgba(color: Color) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let [r, g, b] = [color.r, color.g, color.b].map(|v| byte(srgb_encode(v.clamp(0.0, 1.0))));
    u32::from_be_bytes([r, g, b, byte(color.a)])
}

/// The colour [`to_rgba`] packed.
pub fn from_rgba(rgba: u32) -> Color {
    let [r, g, b, a] = rgba.to_be_bytes().map(|v| f32::from(v) / 255.0);
    Color { r: srgb_decode(r), g: srgb_decode(g), b: srgb_decode(b), a }
}

/// `src` laid out in `style`, its labels measured by `text`; with `hover`, each node and edge
/// also carries what pointing at it lights.
pub fn lay_out(src: &str, style: &DiagramStyle, hover: Option<(Hover, Color)>, text: Rc<dyn Text>) -> Result<Scene, MermaidError> {
    text::measuring(text, || guarded(|| try_scene(src, style, hover))?)
}

/// [`lay_out`] for a source still arriving (pass only its complete lines): held to what the same
/// source laid out as a line shorter (`held`), the diagram only grows. The [`Memory`] is what the
/// next line holds to.
pub fn lay_out_growing(src: &str, style: &DiagramStyle, hover: Option<(Hover, Color)>, held: Option<Arc<Memory>>, text: Rc<dyn Text>) -> (Result<Scene, MermaidError>, Memory) {
    let size = held.as_ref().map_or([0.0; 2], |m| m.size);
    let (scene, mut memory) = layout::steady::build(held, || lay_out(src, style, hover, text));
    // Nor does the card shrink, even as the diagram shrinks to fit a wider layout.
    let scene = scene.map(|mut s| {
        s.size = [s.size[0].max(size[0]), s.size[1].max(size[1])];
        s
    });
    memory.size = scene.as_ref().map_or(size, |s| s.size);
    (scene, memory)
}

/// `scene`, laid out in `style`, as a static, self-contained SVG document: on its card when
/// `framed`, or the title and drawing alone. No scripts, images, external fonts or `url()`s.
pub fn svg(scene: &Scene, style: &DiagramStyle, framed: bool, text: &dyn Lines) -> String {
    canvas::svg::render(scene, style, framed, text)
}

#[cfg(test)]
pub(crate) fn scene(src: &str, paint: &DiagramStyle, hover: Option<(Hover, Color)>) -> Option<Scene> {
    lay_out(src, paint, hover, tests::fonts()).ok()
}

pub(crate) fn try_scene(src: &str, paint: &DiagramStyle, hover: Option<(Hover, Color)>) -> Result<Scene, MermaidError> {
    let parsed = try_parse_with(src, paint.max_items)?;
    let layered = matches!(
        parsed.diagram,
        Diagram::Flowchart(_)
            | Diagram::State(_)
            | Diagram::Class(_)
            | Diagram::Er(_)
            | Diagram::Requirement(_)
            | Diagram::C4(_)
    );
    let drawn = match &parsed.diagram {
        Diagram::Flowchart(f) => graph::flowchart::draw(f, paint, hover),
        Diagram::Sequence(s) => sequence::draw(s, paint),
        Diagram::State(s) => graph::state::draw(s, paint, hover),
        Diagram::Class(c) => graph::class::draw(c, paint, hover),
        Diagram::Er(e) => graph::er::draw(e, paint, hover),
        Diagram::Gantt(g) => chart::gantt::draw(g, paint),
        Diagram::Pie(p) => chart::pie::draw(p, paint),
        Diagram::Mindmap(m) => chart::mindmap::draw(m, paint),
        Diagram::Timeline(t) => chart::timeline::draw(t, paint),
        Diagram::Journey(j) => chart::journey::draw(j, paint),
        Diagram::Git(g) => chart::git::draw(g, paint),
        Diagram::Quadrant(q) => chart::quadrant::draw(q, paint),
        Diagram::XyChart(x) => chart::xychart::draw(x, paint),
        Diagram::Sankey(s) => chart::sankey::draw(s, paint),
        Diagram::Block(b) => graph::block::draw(b, paint),
        Diagram::Requirement(r) => graph::requirement::draw(r, paint, hover),
        Diagram::C4(c) => graph::c4::draw(c, paint, hover),
        Diagram::Architecture(a) => graph::architecture::draw(a, paint, hover),
    };
    let Some(s) = drawn else {
        return Err(if layered {
            MermaidError::LayoutLimitExceeded { diagram: parsed.kind }
        } else {
            MermaidError::NoItems { diagram: parsed.kind, line: None, statement: None }
        });
    };
    Ok(s.with_title(parsed.title, paint))
}

/// Strips one pair of surrounding `"…"` quotes (unescaping `\"`), then runs [`clean`].
pub(crate) fn clean_quoted(s: &str) -> String {
    let t = s.trim();
    if let Some(inner) = t.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return clean(&inner.replace("\\\"", "\""));
    }
    clean(t)
}

/// The first word of a statement, split at whitespace or `:` (`subgraph` in
/// `subgraph one[One]`).
pub(crate) fn keyword(s: &str) -> &str {
    s.split(|c: char| c.is_whitespace() || c == ':').next().unwrap_or("")
}

/// A `title` statement's text, cleaned; `None` when it says nothing.
pub(crate) fn parse_title_rest(s: &str) -> Option<String> {
    let t = clean_quoted(s["title".len()..].trim());
    (!t.is_empty()).then_some(t)
}

/// Mermaid label markup to plain text: `<br>` and `\n` breaks, entity codes, markdown-string backticks.
pub(crate) fn clean(s: &str) -> String {
    let s = s.trim();
    // A markdown string's wrapping pair; backticks inside it mark code ([`canvas::code`]).
    let s = s.strip_prefix('`').and_then(|s| s.strip_suffix('`')).filter(|s| !s.contains('`')).unwrap_or(s);
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find(['<', '#', '&', '\\']) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let lower = rest.get(..6).unwrap_or(rest).to_ascii_lowercase();
        let (rep, len) = if lower.starts_with("<br>") {
            ("\n", 4)
        } else if lower.starts_with("<br/>") {
            ("\n", 5)
        } else if lower.starts_with("<br />") {
            ("\n", 6)
        } else if rest.starts_with("\\n") {
            ("\n", 2)
        } else if rest.starts_with("#quot;") {
            ("\"", 6)
        } else if rest.starts_with("#59;") {
            (";", 4)
        } else if rest.starts_with("#35;") {
            ("#", 4)
        } else if rest.starts_with("&amp;") {
            ("&", 5)
        } else if rest.starts_with("&lt;") {
            ("<", 4)
        } else if rest.starts_with("&gt;") {
            (">", 4)
        } else if rest.starts_with("&quot;") {
            ("\"", 6)
        } else if rest.starts_with("&apos;") || rest.starts_with("#apos;") {
            ("'", 6)
        } else {
            (&rest[..1], 1)
        };
        out.push_str(rep);
        rest = &rest[len..];
    }
    out.push_str(rest);
    out.lines().map(str::trim).collect::<Vec<_>>().join("\n")
}

/// What follows keyword `w` and a space, trimmed.
pub(crate) fn word<'a>(l: &'a str, w: &str) -> Option<&'a str> {
    l.strip_prefix(w).filter(|r| r.is_empty() || r.starts_with(char::is_whitespace)).map(str::trim)
}

/// A line split at `;` outside quotes and brackets (and never at an HTML entity's `;`).
pub(crate) fn statements(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quoted, mut escaped, mut brackets) = (0usize, false, false, 0usize);
    for (i, c) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted {
            match c {
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            '[' | '(' | '{' => brackets += 1,
            ']' | ')' | '}' => brackets = brackets.saturating_sub(1),
            ';' if brackets == 0 => {
                out.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&line[start..]);
    out.into_iter().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with("%%")).collect()
}

/// A byte cursor over one statement.
pub(crate) struct Cur<'a> {
    pub s: &'a str,
    pub i: usize,
}

impl<'a> Cur<'a> {
    pub fn new(s: &'a str) -> Self {
        Cur { s, i: 0 }
    }
    pub fn rest(&self) -> &'a str {
        &self.s[self.i..]
    }
    pub fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }
    pub fn peek2(&self) -> Option<char> {
        self.rest().chars().nth(1)
    }
    pub fn bump(&mut self) {
        if let Some(c) = self.peek() {
            self.i += c.len_utf8();
        }
    }
    pub fn eat(&mut self, t: &str) -> bool {
        let hit = self.rest().starts_with(t);
        if hit {
            self.i += t.len();
        }
        hit
    }
    pub fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }
    pub fn done(&self) -> bool {
        self.i >= self.s.len()
    }
}

#[cfg(test)]
mod tests;
