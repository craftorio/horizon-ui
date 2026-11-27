//! Container screens of a mod's own menu type in vanilla's look: where the slots go (for the mod's `menu_screen`
//! answer) and the panel with its slot frames (drawn in `screen_render_background`, under the items). The texts and
//! buttons of such a screen are an attachment (`server::attach` or `client::attach`), placed in the panel.

use crate::draw::{panel, slot};
use mod_api::{DrawContext, Screen};

/// The size of a slot and of its frame.
pub const SLOT: f32 = 18.0;
/// The hotbar is this far below the first row of the player's inventory.
pub const HOTBAR_BELOW: f32 = 58.0;

/// A block of slots: `count` slots in rows of `columns`, the first item at `at` (from the panel's top left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotGrid {
    pub at: [f32; 2],
    pub columns: usize,
    pub count: usize,
}

impl SlotGrid {
    /// Where each slot's item goes, row by row.
    pub fn positions(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        (0..self.count).map(|i| {
            let (col, row) = ((i % self.columns) as f32, (i / self.columns) as f32);
            [self.at[0] + col * SLOT, self.at[1] + row * SLOT]
        })
    }
}

/// A container screen: its size, the menu's slots in blocks (the menu's slot order is the blocks' order), and the
/// first item of the player's inventory.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuLayout {
    pub width: f32,
    pub height: f32,
    pub grids: Vec<SlotGrid>,
    pub inventory: [f32; 2],
}

impl MenuLayout {
    /// The answer of the mod's `menu_screen`: the slots where the blocks put them; the mod draws the panel
    /// (`draw_background`) and the labels (an attachment).
    pub fn screen(&self) -> Screen {
        Screen {
            width: self.width,
            height: self.height,
            slots: self
                .grids
                .iter()
                .flat_map(|g| g.positions().map(Some).collect::<Vec<_>>())
                .collect(),
            inventory_y: self.inventory[1],
            inventory_x: self.inventory[0],
            own_labels: true,
            own_background: true,
            ..Default::default()
        }
    }

    /// The panel and every slot frame, the player's inventory and hotbar included, with the panel's top left at
    /// `origin` (`ScreenView::rect`).
    pub fn draw_background(&self, draw: &mut dyn DrawContext, origin: [f32; 2]) {
        let [x, y] = origin;
        panel(draw, [x, y, self.width, self.height]);
        for grid in &self.grids {
            for [sx, sy] in grid.positions() {
                slot(draw, [x + sx, y + sy]);
            }
        }
        let inventory = SlotGrid {
            at: self.inventory,
            columns: 9,
            count: 27,
        };
        let hotbar = SlotGrid {
            at: [self.inventory[0], self.inventory[1] + HOTBAR_BELOW],
            columns: 9,
            count: 9,
        };
        for [sx, sy] in inventory.positions().chain(hotbar.positions()) {
            slot(draw, [x + sx, y + sy]);
        }
    }

    /// The number of the menu's own slots.
    pub fn slots(&self) -> usize {
        self.grids.iter().map(|g| g.count).sum()
    }
}
