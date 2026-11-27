//! HUD elements: small trees (labels, progress bars, icons) in the HUD layer `craftorio_ui:hud`. Each has an owner
//! mod, an id, an anchor and a time to live, so a lost "remove" cannot leave it on the screen.

use crate::layout::{Measure, layout, natural};
use crate::text::GameMeasure;
use crate::tree::{BarColor, Group, Kind, Label, Node};
use mod_api::{ClientHost, DrawContext};
use serde::{Deserialize, Serialize};

/// The id of the HUD layer.
pub const LAYER: &str = "craftorio_ui:hud";
/// A tick of the game, in milliseconds.
const TICK_MS: f32 = 50.0;

/// Where HUD elements go. Elements of one anchor stack and do not cover each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    /// At the top, in the middle.
    Top,
    /// Under the crosshair.
    #[default]
    Center,
    /// Over the hotbar and the action bar.
    AboveHotbar,
}

/// One HUD element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hud {
    #[serde(default)]
    pub anchor: Anchor,
    pub root: Node,
    /// Added to each progress bar's value each tick, so the bar moves between two messages.
    #[serde(default)]
    pub rate: f32,
    /// Ticks the element stays without a new message.
    pub ttl: u32,
}

impl Hud {
    /// A progress bar with a label over it.
    pub fn progress(label: Label, value: f32, rate: f32, color: BarColor, ttl: u32) -> Self {
        let root = Node::new(Kind::Progress {
            value,
            label: Some(label),
            color,
        });
        Hud {
            anchor: Anchor::Center,
            root,
            rate,
            ttl,
        }
    }
    /// Lines of text, centred, with a shadow.
    pub fn lines(lines: Vec<(Label, u32)>, ttl: u32) -> Self {
        let children = lines
            .into_iter()
            .map(|(text, color)| {
                Node::new(Kind::Label {
                    text,
                    color,
                    shadow: true,
                    scale: 1.0,
                })
            })
            .collect();
        let root = Node::new(Kind::Column(Group {
            children,
            gap: 2.0,
            padding: 0.0,
            align: crate::tree::Align::Center,
        }));
        Hud {
            anchor: Anchor::AboveHotbar,
            root,
            rate: 0.0,
            ttl,
        }
    }
    pub fn at(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
}

struct Entry {
    owner: String,
    id: String,
    hud: Hud,
    /// `host.millis()` when it came.
    at: u64,
}

#[derive(Default)]
pub struct Huds {
    entries: Vec<Entry>,
}

impl Huds {
    /// Shows `hud`, in place of the element of the same owner and id.
    pub fn show(&mut self, owner: &str, id: &str, hud: Hud, now: u64) {
        self.remove(owner, id);
        self.entries.push(Entry {
            owner: owner.into(),
            id: id.into(),
            hud,
            at: now,
        });
    }

    pub fn remove(&mut self, owner: &str, id: &str) {
        self.entries.retain(|e| e.owner != owner || e.id != id);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Forgets the elements whose time ended.
    pub fn expire(&mut self, now: u64) {
        self.entries
            .retain(|e| (now.saturating_sub(e.at) as f32) < e.hud.ttl as f32 * TICK_MS);
    }

    pub fn draw(&self, draw: &mut dyn DrawContext, host: &dyn ClientHost) {
        let now = host.millis();
        let [w, h] = draw.size();
        let mut next = [8.0, h / 2.0 + 12.0, h - 72.0];
        for e in &self.entries {
            let ticks = now.saturating_sub(e.at) as f32 / TICK_MS;
            let root = moved(&e.hud.root, e.hud.rate * ticks);
            let size = {
                let m = GameMeasure { host, draw: &*draw };
                natural(&root, &m as &dyn Measure)
            };
            let x = ((w - size[0]) / 2.0).floor();
            let y = match e.hud.anchor {
                Anchor::Top => {
                    let y = next[0];
                    next[0] += size[1] + 4.0;
                    y
                }
                Anchor::Center => {
                    let y = next[1];
                    next[1] += size[1] + 4.0;
                    y
                }
                Anchor::AboveHotbar => {
                    next[2] -= size[1];
                    let y = next[2];
                    next[2] -= 4.0;
                    y
                }
            };
            let laid = {
                let m = GameMeasure { host, draw: &*draw };
                layout(&root, [x, y.floor(), size[0], size[1]], &m)
            };
            for (node, r) in root.flatten().into_iter().zip(laid.rects) {
                crate::draw::widget(draw, host, node, r, false);
            }
        }
    }
}

/// The tree with each progress bar moved on by `by`.
fn moved(root: &Node, by: f32) -> Node {
    let mut root = root.clone();
    if by != 0.0 {
        fn walk(node: &mut Node, by: f32) {
            match &mut node.kind {
                Kind::Progress { value, .. } => *value = (*value + by).clamp(0.0, 1.0),
                Kind::Row(g) | Kind::Column(g) | Kind::Stack(g) | Kind::Grid { group: g, .. } => {
                    g.children.iter_mut().for_each(|c| walk(c, by))
                }
                Kind::Scroll { child } | Kind::Panel { child, .. } => walk(child, by),
                _ => {}
            }
        }
        walk(&mut root, by);
    }
    root
}
