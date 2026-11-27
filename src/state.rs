//! The state of one open tree on the client: focus, scroll, drags, and what each input does. No game here; text
//! fields are edited by Horizon's own text field (`crate::fields`), this module only gives them the focus.

use crate::event::{Action, Event, Value};
use crate::layout::{Layout, Measure, inside, layout};
use crate::tree::{Kind, Node};
use std::collections::HashMap;

pub const SHIFT: u32 = 1;

/// What kind of widget a node is, without its data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Button,
    Checkbox,
    Slider,
    Cycle,
    Field,
    Scroll,
    Other,
}

pub fn tag(kind: &Kind) -> Tag {
    match kind {
        Kind::Button { .. } => Tag::Button,
        Kind::Checkbox { .. } => Tag::Checkbox,
        Kind::Slider { .. } => Tag::Slider,
        Kind::Cycle { .. } => Tag::Cycle,
        Kind::TextField { .. } => Tag::Field,
        Kind::Scroll { .. } => Tag::Scroll,
        _ => Tag::Other,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drag {
    Slider(usize),
    /// The scroll bar of scroll area `0`, held `1` pixels below the top of its handle.
    Bar(usize, f32),
}

/// What an input did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Input {
    /// A widget took the input: the hook sets `canceled`.
    pub handled: bool,
    pub events: Vec<Event>,
    /// Play vanilla's click.
    pub click: bool,
    /// The widget to speak: it got the focus or a new value.
    pub narrate: Option<usize>,
}

impl Input {
    pub(crate) fn taken() -> Self {
        Input {
            handled: true,
            ..Default::default()
        }
    }
}

/// A tree, its layout, and the player's state in it.
pub struct State {
    pub root: Node,
    pub layout: Layout,
    pub(crate) parents: Vec<Option<usize>>,
    pub focus: Option<usize>,
    pub(crate) scroll: HashMap<usize, f32>,
    pub(crate) drag: Option<Drag>,
}

impl State {
    pub fn new(root: Node) -> Self {
        let mut state = State {
            root,
            layout: Layout::default(),
            parents: Vec::new(),
            focus: None,
            scroll: HashMap::new(),
            drag: None,
        };
        state.parents = parents(&state.root);
        state
    }

    /// Lays the tree out in `area` again. The scroll stays, within the new room.
    pub fn relayout(&mut self, area: [f32; 4], m: &dyn Measure) {
        self.parents = parents(&self.root);
        self.layout = layout(&self.root, area, m);
        let keys: Vec<usize> = self.scroll.keys().copied().collect();
        for i in keys {
            let max = self.scroll_max(i);
            self.scroll.entry(i).and_modify(|s| *s = s.clamp(0.0, max));
        }
    }

    pub fn nodes(&self) -> Vec<&Node> {
        self.root.flatten()
    }

    /// The kind of node `i`.
    pub fn tag(&self, i: usize) -> Tag {
        self.nodes().get(i).map_or(Tag::Other, |n| tag(&n.kind))
    }

    /// Where node `i` is on the screen now: its layout rect moved by the scroll areas around it.
    pub fn rect(&self, i: usize) -> Option<[f32; 4]> {
        let mut r = *self.layout.rects.get(i)?;
        for s in self.scroll_areas(i) {
            r[1] -= self.scroll(s);
        }
        Some(r)
    }

    /// Whether the point is on node `i` and not cut off by a scroll area around it.
    pub(crate) fn over(&self, i: usize, p: [f32; 2]) -> bool {
        self.rect(i).is_some_and(|r| inside(r, p))
            && self
                .scroll_areas(i)
                .iter()
                .all(|s| self.rect(*s).is_some_and(|r| inside(r, p)))
    }

    /// The widget the player can use under the point, the last drawn first.
    pub fn hit(&self, p: [f32; 2]) -> Option<usize> {
        let nodes = self.nodes();
        (0..nodes.len())
            .rev()
            .find(|i| nodes[*i].interactive() && nodes[*i].active && self.over(*i, p))
    }

    /// The node with a tooltip under the point.
    pub fn tooltip_at(&self, p: [f32; 2]) -> Option<usize> {
        let nodes = self.nodes();
        (0..nodes.len())
            .rev()
            .find(|i| !nodes[*i].tooltip.is_empty() && self.over(*i, p))
    }

    /// The widgets that take the focus, in order.
    fn focusable(&self) -> Vec<usize> {
        let nodes = self.nodes();
        (0..nodes.len())
            .filter(|i| nodes[*i].interactive() && nodes[*i].active)
            .collect()
    }

    /// Tab (or Shift+Tab): the next (or the one before) widget, round.
    pub fn move_focus(&mut self, back: bool) -> Input {
        let order = self.focusable();
        if order.is_empty() {
            return Input::default();
        }
        let at = self.focus.and_then(|f| order.iter().position(|i| *i == f));
        let next = match (at, back) {
            (None, false) => 0,
            (None, true) => order.len() - 1,
            (Some(a), false) => (a + 1) % order.len(),
            (Some(a), true) => (a + order.len() - 1) % order.len(),
        };
        self.focus = Some(order[next]);
        self.reveal(order[next]);
        Input {
            handled: true,
            narrate: self.focus,
            ..Default::default()
        }
    }

    /// Scrolls the areas around node `i` so that it shows.
    fn reveal(&mut self, i: usize) {
        for s in self.scroll_areas(i) {
            let (Some(area), Some(r)) = (self.layout.rects.get(s).copied(), self.layout.rects.get(i).copied()) else {
                continue;
            };
            let top = r[1] - area[1];
            let now = self.scroll(s);
            let new = if top < now {
                top
            } else if top + r[3] > now + area[3] {
                top + r[3] - area[3]
            } else {
                now
            };
            self.scroll.insert(s, new.clamp(0.0, self.scroll_max(s)));
        }
    }

    fn id(&self, i: usize) -> String {
        self.nodes()[i].id.clone().unwrap_or_default()
    }

    fn event(&self, i: usize, action: Action, value: Option<Value>) -> Event {
        Event {
            node: self.id(i),
            action,
            value,
        }
    }

    /// Uses widget `i` as a press does: a button is pressed, a checkbox turns, a cycle button goes on (`back`: back).
    fn activate(&mut self, i: usize, back: bool) -> Input {
        let id = self.id(i);
        let Some(node) = self.root.find_mut(&id) else {
            return Input::default();
        };
        let (action, value) = match &mut node.kind {
            Kind::Button { .. } => (Action::Pressed, None),
            Kind::Checkbox { checked, .. } => {
                *checked = !*checked;
                (Action::Changed, Some(Value::Bool(*checked)))
            }
            Kind::Cycle { options, index, .. } => {
                *index = if back {
                    (*index + options.len() - 1) % options.len()
                } else {
                    (*index + 1) % options.len()
                };
                (Action::Changed, Some(Value::Number(*index as f64)))
            }
            _ => return Input::taken(),
        };
        let event = self.event(i, action, value);
        Input {
            handled: true,
            events: vec![event],
            click: true,
            narrate: Some(i),
        }
    }

    /// Sets slider `i` from the mouse's x.
    fn slide(&mut self, i: usize, x: f32) -> Input {
        let Some(r) = self.rect(i) else {
            return Input::default();
        };
        let id = self.id(i);
        let Some(Kind::Slider {
            min, max, step, value, ..
        }) = self.root.find_mut(&id).map(|n| &mut n.kind)
        else {
            return Input::default();
        };
        let new = slider_value(
            *min,
            *max,
            *step,
            ((x - r[0] - 4.0) / (r[2] - 8.0)).clamp(0.0, 1.0) as f64,
        );
        if new == *value {
            return Input::taken();
        }
        *value = new;
        let event = self.event(i, Action::Changed, Some(Value::Number(new)));
        Input {
            handled: true,
            events: vec![event],
            click: false,
            narrate: Some(i),
        }
    }

    /// A mouse button went down at `p`.
    pub fn press(&mut self, p: [f32; 2], button: i32) -> Input {
        if let Some(bar) = self.bar_at(p) {
            let handle = self.handle(bar);
            let grab = if p[1] >= handle[1] && p[1] < handle[1] + handle[3] {
                p[1] - handle[1]
            } else {
                handle[3] / 2.0
            };
            self.drag = Some(Drag::Bar(bar, grab));
            self.bar_to(bar, p[1] - grab);
            return Input::taken();
        }
        let Some(i) = self.hit(p) else {
            if button == 0 {
                self.focus = None;
            }
            return Input::default();
        };
        let kind = self.tag(i);
        if button != 0 && kind != Tag::Cycle {
            return Input::taken();
        }
        self.focus = Some(i);
        match kind {
            Tag::Slider => {
                self.drag = Some(Drag::Slider(i));
                let mut input = self.slide(i, p[0]);
                input.click = true;
                input
            }
            Tag::Field => Input::taken(),
            _ => self.activate(i, button == 1),
        }
    }

    pub fn release(&mut self) -> Input {
        if self.drag.take().is_some() {
            Input::taken()
        } else {
            Input::default()
        }
    }

    /// The mouse moved to `p` with a button held.
    pub fn dragged(&mut self, p: [f32; 2]) -> Input {
        match self.drag {
            Some(Drag::Slider(i)) => self.slide(i, p[0]),
            Some(Drag::Bar(bar, grab)) => {
                self.bar_to(bar, p[1] - grab);
                Input::taken()
            }
            None => Input::default(),
        }
    }

    /// A key went down. Tab and Shift+Tab, the up and down arrows move the focus; Enter and Space use the focused
    /// widget; left and right change a slider or a cycle button. A focused text field gets the other keys elsewhere.
    pub fn key(&mut self, key: &str, modifiers: u32) -> Input {
        let focused = self.focus.map(|f| self.tag(f));
        let in_field = focused == Some(Tag::Field);
        match key {
            "key.keyboard.tab" => self.move_focus(modifiers & SHIFT != 0),
            "key.keyboard.down" if !in_field => self.move_focus(false),
            "key.keyboard.up" if !in_field => self.move_focus(true),
            "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.space" if !in_field => {
                match self.focus {
                    Some(i) if focused != Some(Tag::Slider) => self.activate(i, false),
                    _ => Input::default(),
                }
            }
            "key.keyboard.left" | "key.keyboard.right" if !in_field => {
                let back = key.ends_with("left");
                match (self.focus, focused) {
                    (Some(i), Some(Tag::Cycle)) => self.activate(i, back),
                    (Some(i), Some(Tag::Slider)) => self.step(i, back),
                    _ => Input::default(),
                }
            }
            _ => Input::default(),
        }
    }

    /// Moves slider `i` one step (a hundredth of its range without a step).
    fn step(&mut self, i: usize, back: bool) -> Input {
        let id = self.id(i);
        let Some(Kind::Slider {
            min, max, step, value, ..
        }) = self.root.find_mut(&id).map(|n| &mut n.kind)
        else {
            return Input::default();
        };
        let by = if *step > 0.0 { *step } else { (*max - *min) / 100.0 };
        let new = (*value + if back { -by } else { by }).clamp(*min, *max);
        *value = slider_value(*min, *max, *step, (new - *min) / (*max - *min));
        let value = *value;
        let event = self.event(i, Action::Changed, Some(Value::Number(value)));
        Input {
            handled: true,
            events: vec![event],
            click: false,
            narrate: Some(i),
        }
    }
}

/// A slider's value at `share` (0 to 1) of its range, on its step.
pub fn slider_value(min: f64, max: f64, step: f64, share: f64) -> f64 {
    let raw = min + share * (max - min);
    if step > 0.0 {
        (min + ((raw - min) / step).round() * step).clamp(min, max)
    } else {
        raw
    }
}

/// The parent of each node, by its index in `Node::flatten`.
fn parents(root: &Node) -> Vec<Option<usize>> {
    let mut out = Vec::new();
    fn walk(node: &Node, parent: Option<usize>, out: &mut Vec<Option<usize>>) {
        let me = out.len();
        out.push(parent);
        for child in node.children() {
            walk(child, Some(me), out);
        }
    }
    walk(root, None, &mut out);
    out
}
