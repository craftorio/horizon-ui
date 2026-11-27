//! Scroll areas: the offset, the wheel, the scroll bar and its handle. Part of `State`.

use crate::layout::{SCROLL_BAR, inside};
use crate::state::{Input, State};
use crate::tree::Kind;

/// The wheel moves a scroll area this many GUI pixels a notch.
pub const WHEEL_STEP: f32 = 18.0;

impl State {
    /// The scroll offset of scroll area `i`.
    pub fn scroll(&self, i: usize) -> f32 {
        self.scroll.get(&i).copied().unwrap_or(0.0)
    }

    /// How far scroll area `i` can scroll: its child's height less its own.
    pub fn scroll_max(&self, i: usize) -> f32 {
        match (self.layout.rects.get(i), self.layout.rects.get(i + 1)) {
            (Some(area), Some(child)) => (child[3] - area[3]).max(0.0),
            _ => 0.0,
        }
    }

    /// The scroll areas around node `i`, the nearest first.
    pub fn scroll_areas(&self, i: usize) -> Vec<usize> {
        let nodes = self.nodes();
        let mut out = Vec::new();
        let mut at = self.parents.get(i).copied().flatten();
        while let Some(p) = at {
            if matches!(nodes[p].kind, Kind::Scroll { .. }) {
                out.push(p);
            }
            at = self.parents.get(p).copied().flatten();
        }
        out
    }

    /// The wheel at `p`: the scroll area under it moves (the nearest one that can).
    pub fn wheel(&mut self, p: [f32; 2], dy: f64) -> Input {
        let nodes = self.nodes();
        let areas: Vec<usize> = (0..nodes.len())
            .rev()
            .filter(|i| {
                matches!(nodes[*i].kind, Kind::Scroll { .. }) && self.over_area(*i, p) && self.scroll_max(*i) > 0.0
            })
            .collect();
        let Some(area) = areas.first().copied() else {
            return Input::default();
        };
        let new = (self.scroll(area) - dy as f32 * WHEEL_STEP).clamp(0.0, self.scroll_max(area));
        self.scroll.insert(area, new);
        Input::taken()
    }

    pub(crate) fn over_area(&self, i: usize, p: [f32; 2]) -> bool {
        self.rect(i).is_some_and(|r| inside(r, p))
    }

    /// The track of scroll area `i`'s bar, at its right.
    pub fn track(&self, i: usize) -> [f32; 4] {
        let r = self.rect(i).unwrap_or_default();
        [r[0] + r[2] - SCROLL_BAR, r[1], SCROLL_BAR, r[3]]
    }

    /// The handle of scroll area `i`'s bar: as high as the share that shows, at least 32 pixels.
    pub fn handle(&self, i: usize) -> [f32; 4] {
        let t = self.track(i);
        let max = self.scroll_max(i);
        let content = t[3] + max;
        let h = (t[3] * t[3] / content.max(1.0)).clamp(32.0_f32.min(t[3]), t[3]);
        let y = if max > 0.0 {
            t[1] + (t[3] - h) * self.scroll(i) / max
        } else {
            t[1]
        };
        [t[0], y, t[2], h]
    }

    pub(crate) fn bar_at(&self, p: [f32; 2]) -> Option<usize> {
        let nodes = self.nodes();
        (0..nodes.len()).rev().find(|i| {
            matches!(nodes[*i].kind, Kind::Scroll { .. }) && self.scroll_max(*i) > 0.0 && inside(self.track(*i), p)
        })
    }

    /// Puts the top of scroll area `bar`'s handle at `y`.
    pub(crate) fn bar_to(&mut self, bar: usize, y: f32) {
        let t = self.track(bar);
        let h = self.handle(bar)[3];
        let share = if t[3] > h {
            ((y - t[1]) / (t[3] - h)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.scroll.insert(bar, share * self.scroll_max(bar));
    }
}
