//! The layout: a rect for each node of a tree, in GUI pixels. No game here: the text width comes from the caller.

use crate::tree::{Align, Group, Kind, Label, Node, Size};

/// Vanilla's sizes.
pub const BUTTON_H: f32 = 20.0;
pub const LINE_H: f32 = 9.0;
pub const SLIDER_W: f32 = 150.0;
pub const FIELD_W: f32 = 150.0;
pub const ICON: f32 = 16.0;
pub const BAR_W: f32 = 182.0;
pub const BAR_H: f32 = 5.0;
/// The scroll bar of a scroll area, and the room it takes.
pub const SCROLL_BAR: f32 = 6.0;
pub const SCROLL_ROOM: f32 = 8.0;

/// What the layout needs from the game: the width of a text.
pub trait Measure {
    fn width(&self, label: &Label) -> f32;
    /// The text of a cycle button: "Mode: Fast".
    fn cycle_width(&self, label: &Label, option: &Label) -> f32 {
        self.width(label) + self.width(&Label::text(": ")) + self.width(option)
    }
}

/// The rects of a tree's nodes, by their index in `Node::flatten`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub rects: Vec<[f32; 4]>,
}

/// What a node needs, width and height, without the room its parent gives it.
pub fn natural(node: &Node, m: &dyn Measure) -> [f32; 2] {
    let content = content(node, m);
    let pick = |size: Size, c: f32| match size {
        Size::Fixed(v) => v,
        _ => c,
    };
    [pick(node.width, content[0]), pick(node.height, content[1])]
}

fn content(node: &Node, m: &dyn Measure) -> [f32; 2] {
    match &node.kind {
        Kind::Row(g) => along(g, m, 0),
        Kind::Column(g) => along(g, m, 1),
        Kind::Stack(g) => {
            let sizes: Vec<_> = g.children.iter().map(|c| natural(c, m)).collect();
            let w = sizes.iter().map(|s| s[0]).fold(0.0, f32::max);
            let h = sizes.iter().map(|s| s[1]).fold(0.0, f32::max);
            [w + 2.0 * g.padding, h + 2.0 * g.padding]
        }
        Kind::Grid { columns, group } => {
            let [cw, ch] = cell(group, m);
            let rows = group.children.len().div_ceil(*columns) as f32;
            let cols = (*columns).min(group.children.len().max(1)) as f32;
            [
                cols * cw + (cols - 1.0).max(0.0) * group.gap + 2.0 * group.padding,
                rows * ch + (rows - 1.0).max(0.0) * group.gap + 2.0 * group.padding,
            ]
        }
        Kind::Scroll { child } => {
            let [w, h] = natural(child, m);
            [w + SCROLL_ROOM, h]
        }
        Kind::Panel { child, padding } => {
            let [w, h] = natural(child, m);
            [w + 2.0 * padding, h + 2.0 * padding]
        }
        Kind::Spacer => [0.0, 0.0],
        Kind::Label { text, scale, .. } => [m.width(text) * scale, LINE_H * scale],
        Kind::Button { label, .. } => [(m.width(label) + 20.0).max(40.0), BUTTON_H],
        Kind::Checkbox { label, .. } => [BUTTON_H + 4.0 + m.width(label), BUTTON_H],
        Kind::Slider { .. } => [SLIDER_W, BUTTON_H],
        Kind::Cycle { label, options, .. } => {
            let w = options.iter().map(|o| m.cycle_width(label, o)).fold(0.0, f32::max);
            [w + 20.0, BUTTON_H]
        }
        Kind::TextField { .. } => [FIELD_W, BUTTON_H],
        Kind::Icon { .. } => [ICON, ICON],
        Kind::Progress { label, .. } => [BAR_W, BAR_H + if label.is_some() { LINE_H + 2.0 } else { 0.0 }],
    }
}

/// A row (axis 0) or a column (axis 1).
fn along(g: &Group, m: &dyn Measure, axis: usize) -> [f32; 2] {
    let sizes: Vec<_> = g.children.iter().map(|c| natural(c, m)).collect();
    let main: f32 = sizes.iter().map(|s| s[axis]).sum::<f32>() + gaps(g);
    let cross = sizes.iter().map(|s| s[1 - axis]).fold(0.0, f32::max);
    let mut out = [0.0; 2];
    out[axis] = main + 2.0 * g.padding;
    out[1 - axis] = cross + 2.0 * g.padding;
    out
}

fn gaps(g: &Group) -> f32 {
    g.gap * (g.children.len().saturating_sub(1)) as f32
}

/// The size of one cell of a grid: the biggest child.
fn cell(g: &Group, m: &dyn Measure) -> [f32; 2] {
    let sizes: Vec<_> = g.children.iter().map(|c| natural(c, m)).collect();
    [
        sizes.iter().map(|s| s[0]).fold(0.0, f32::max),
        sizes.iter().map(|s| s[1]).fold(0.0, f32::max),
    ]
}

/// Lays `root` out in `area`: the root takes all of it.
pub fn layout(root: &Node, area: [f32; 4], m: &dyn Measure) -> Layout {
    let mut out = Layout::default();
    arrange(root, area, m, &mut out);
    out
}

/// The size of a node in a box of `room`: a fill takes the room, the others what they need (at most the room for a
/// fill on the other axis).
fn fit(node: &Node, room: [f32; 2], m: &dyn Measure) -> [f32; 2] {
    let n = natural(node, m);
    let one = |size: Size, natural: f32, room: f32| match size {
        Size::Fill(_) => room,
        _ => natural,
    };
    [one(node.width, n[0], room[0]), one(node.height, n[1], room[1])]
}

fn offset(align: Align, room: f32, size: f32) -> f32 {
    match align {
        Align::Start => 0.0,
        Align::Center => ((room - size) / 2.0).floor(),
        Align::End => room - size,
    }
}

fn arrange(node: &Node, rect: [f32; 4], m: &dyn Measure, out: &mut Layout) {
    out.rects.push(rect);
    let [x, y, w, h] = rect;
    match &node.kind {
        Kind::Row(g) => line(g, rect, m, out, 0),
        Kind::Column(g) => line(g, rect, m, out, 1),
        Kind::Stack(g) => {
            let inner = inset(rect, g.padding);
            for child in &g.children {
                let [cw, ch] = fit(child, [inner[2], inner[3]], m);
                let at = [
                    inner[0] + offset(g.align, inner[2], cw),
                    inner[1] + offset(g.align, inner[3], ch),
                    cw,
                    ch,
                ];
                arrange(child, at, m, out);
            }
        }
        Kind::Grid { columns, group } => {
            let inner = inset(rect, group.padding);
            let cols = *columns as f32;
            let cw = ((inner[2] - group.gap * (cols - 1.0)) / cols).max(0.0);
            let ch = cell(group, m)[1];
            for (i, child) in group.children.iter().enumerate() {
                let (col, row) = ((i % columns) as f32, (i / columns) as f32);
                let [w, h] = fit(child, [cw, ch], m);
                let at = [
                    inner[0] + col * (cw + group.gap),
                    inner[1] + row * (ch + group.gap),
                    w,
                    h,
                ];
                arrange(child, at, m, out);
            }
        }
        Kind::Scroll { child } => {
            let width = (w - SCROLL_ROOM).max(0.0);
            let [_, ch] = fit(child, [width, h], m);
            arrange(child, [x, y, width, ch.max(h)], m, out);
        }
        Kind::Panel { child, padding } => arrange(child, inset(rect, *padding), m, out),
        _ => {}
    }
}

fn inset(r: [f32; 4], p: f32) -> [f32; 4] {
    [r[0] + p, r[1] + p, (r[2] - 2.0 * p).max(0.0), (r[3] - 2.0 * p).max(0.0)]
}

/// A row or a column: the fills share what the others leave.
fn line(g: &Group, rect: [f32; 4], m: &dyn Measure, out: &mut Layout, axis: usize) {
    let inner = inset(rect, g.padding);
    let (main_room, cross_room) = (inner[2 + axis], inner[3 - axis]);
    let weights: Vec<f32> = g
        .children
        .iter()
        .map(|c| match if axis == 0 { c.width } else { c.height } {
            Size::Fill(weight) => weight.max(0.0),
            _ => 0.0,
        })
        .collect();
    let fixed: f32 = g
        .children
        .iter()
        .zip(&weights)
        .filter(|(_, w)| **w == 0.0)
        .map(|(c, _)| natural(c, m)[axis])
        .sum();
    let total: f32 = weights.iter().sum();
    let left = (main_room - fixed - gaps(g)).max(0.0);
    let mut at = inner[axis];
    for (child, weight) in g.children.iter().zip(&weights) {
        let mut room = [0.0; 2];
        room[axis] = if *weight > 0.0 {
            left * weight / total
        } else {
            natural(child, m)[axis]
        };
        room[1 - axis] = cross_room;
        let size = fit(child, room, m);
        let mut r = [0.0; 4];
        r[axis] = at;
        r[1 - axis] = inner[1 - axis] + offset(g.align, cross_room, size[1 - axis]);
        r[2] = size[0];
        r[3] = size[1];
        arrange(child, r, m, out);
        at += room[axis] + g.gap;
    }
}

/// Whether point `p` is in rect `r`.
pub fn inside(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}
