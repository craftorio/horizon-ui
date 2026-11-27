//! A tree on the client screen: its state, its text fields, where it is, and its drawing and input. A mod screen
//! (`crate::screens`), widgets on a game screen (`crate::attach`) and the HUD (`crate::hud`) each use views.

use crate::draw;
use crate::event::{Change, Event, apply};
use crate::fields::Fields;
use crate::layout::{Measure, natural};
use crate::state::{Input, State, Tag};
use crate::text::{GameMeasure, resolve};
use crate::tree::{Kind, Node};
use mod_api::{ClientHost, DrawContext};

/// Where a view goes in its room: `anchor` is a point of the room (0 to 1 on each axis), `offset` GUI pixels from
/// there, and `align` the point of the view (0 to 1) that is put there. The default centres the view in the room.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Place {
    pub anchor: [f32; 2],
    #[serde(default)]
    pub offset: [f32; 2],
    pub align: [f32; 2],
}

impl Default for Place {
    fn default() -> Self {
        Place::CENTER
    }
}

impl Place {
    pub const CENTER: Place = Place {
        anchor: [0.5, 0.5],
        offset: [0.0, 0.0],
        align: [0.5, 0.5],
    };
    /// Under the room, at its right edge, 4 pixels down: a strip of buttons under a container window.
    pub const BELOW: Place = Place {
        anchor: [1.0, 1.0],
        offset: [0.0, 4.0],
        align: [1.0, 0.0],
    };
    /// Right of the room, at its top, 4 pixels away: a side panel.
    pub const RIGHT: Place = Place {
        anchor: [1.0, 0.0],
        offset: [4.0, 0.0],
        align: [0.0, 0.0],
    };
    /// Over vanilla's first pause menu button ("Back to Game", at `height / 4 + 8`), 24 pixels higher, centred.
    pub const PAUSE_TOP: Place = Place {
        anchor: [0.5, 0.25],
        offset: [0.0, -16.0],
        align: [0.5, 0.0],
    };
    /// Inside the room, at `[x, y]` from its top left.
    pub fn inside(x: f32, y: f32) -> Place {
        Place {
            anchor: [0.0, 0.0],
            offset: [x, y],
            align: [0.0, 0.0],
        }
    }
    pub fn rect(&self, room: [f32; 4], size: [f32; 2]) -> [f32; 4] {
        let x = room[0] + room[2] * self.anchor[0] + self.offset[0] - size[0] * self.align[0];
        let y = room[1] + room[3] * self.anchor[1] + self.offset[1] - size[1] * self.align[1];
        [x.floor(), y.floor(), size[0], size[1]]
    }
}

pub struct View {
    pub state: State,
    fields: Fields,
    /// The room and the place of the last layout; a change lays the tree out again.
    laid: Option<([f32; 4], Place)>,
    dirty: bool,
}

impl View {
    pub fn new(root: Node) -> Self {
        View {
            state: State::new(root),
            fields: Fields::default(),
            laid: None,
            dirty: true,
        }
    }

    /// Lays the view out in `room` at `place`, when either or the tree changed. The rect it takes.
    pub fn place(&mut self, host: &dyn ClientHost, draw: &dyn DrawContext, room: [f32; 4], place: Place) -> [f32; 4] {
        if self.dirty || self.laid != Some((room, place)) {
            let m = GameMeasure { host, draw };
            let size = natural(&self.state.root, &m as &dyn Measure);
            self.state.relayout(place.rect(room, size), &m);
            self.fields.sync(host, &self.state);
            self.laid = Some((room, place));
            self.dirty = false;
        }
        self.state.layout.rects.first().copied().unwrap_or_default()
    }

    pub fn draw(&mut self, draw: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        draw::draw(draw, host, &self.state, mouse);
        self.fields.draw(draw, host, mouse);
    }

    pub fn tooltip(&self, draw: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        draw::tooltip(draw, host, &self.state, mouse);
    }

    /// Whether the point is on this view (its root's rect).
    pub fn covers(&self, p: [f32; 2]) -> bool {
        self.state
            .layout
            .rects
            .first()
            .is_some_and(|r| crate::layout::inside(*r, p))
    }

    pub fn press(&mut self, host: &dyn ClientHost, at: [f32; 2], button: i32, modifiers: u32) -> Input {
        let mut input = self.state.press(at, button);
        self.fields.focus(host, &self.state);
        if self.state.focus.is_some_and(|f| self.state.tag(f) == Tag::Field) && input.handled {
            self.fields.press(host, at, button, modifiers);
        }
        if input.click {
            click(host);
            input.click = false;
        }
        input
    }

    pub fn release(&mut self, button: i32) -> Input {
        self.fields.release(button);
        self.state.release()
    }

    pub fn dragged(&mut self, host: &dyn ClientHost, at: [f32; 2], button: i32) -> Input {
        self.fields.dragged(host, at, button);
        self.state.dragged(at)
    }

    pub fn wheel(&mut self, at: [f32; 2], dy: f64) -> Input {
        self.state.wheel(at, dy)
    }

    pub fn key(&mut self, host: &dyn ClientHost, key: &str, modifiers: u32) -> Input {
        let (taken, events) = self.fields.key(host, &mut self.state, key, modifiers);
        if taken && key != "key.keyboard.tab" {
            return Input {
                handled: true,
                events,
                ..Default::default()
            };
        }
        let mut input = self.state.key(key, modifiers);
        self.fields.focus(host, &self.state);
        if input.click {
            click(host);
            input.click = false;
        }
        input
    }

    pub fn char_typed(&mut self, host: &dyn ClientHost, c: char) -> Input {
        let (handled, events) = self.fields.char_typed(host, &mut self.state, c);
        Input {
            handled,
            events,
            ..Default::default()
        }
    }

    /// A change from the mod or the server.
    pub fn change(&mut self, id: &str, change: &Change) -> bool {
        let done = apply(&mut self.state.root, id, change);
        self.fields.set_text(&self.state);
        self.dirty = true;
        done
    }

    /// What the narrator says for widget `i`: its label and its value.
    pub fn narration(&self, host: &dyn ClientHost, i: usize) -> Option<String> {
        let node = self.state.nodes().get(i).copied()?;
        let r = |l| resolve(&host, l);
        Some(match &node.kind {
            Kind::Button { label, .. } => r(label),
            Kind::Checkbox { label, checked } => {
                let state = if *checked {
                    "craftorio_ui.checked"
                } else {
                    "craftorio_ui.not_checked"
                };
                format!("{}: {}", r(label), r(&crate::tree::Label::key(state)))
            }
            Kind::Slider { label, value, .. } => format!("{}: {value}", r(label)),
            Kind::Cycle { label, options, index } => {
                format!("{}: {}", r(label), options.get(*index).map(r).unwrap_or_default())
            }
            _ => return None,
        })
    }

    /// The events of an input, as the screen's handler gets them.
    pub fn take(input: &mut Input) -> Vec<Event> {
        std::mem::take(&mut input.events)
    }
}

/// Vanilla's button click.
pub fn click(host: &dyn ClientHost) {
    host.play_local_sound(&mod_api::SoundPlay::ui("minecraft:ui.button.click"), 0);
}
