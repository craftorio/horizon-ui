//! Tests without the game.

mod layout_tests;
mod state_tests;
mod tree_tests;

use crate::layout::Measure;
use crate::tree::Label;

/// Each character is 6 GUI pixels wide, as most of the Minecraft font.
pub struct Mono;

impl Measure for Mono {
    fn width(&self, label: &Label) -> f32 {
        match label {
            Label::Text { text } => text.chars().count() as f32 * 6.0,
            Label::Key { key, .. } => key.chars().count() as f32 * 6.0,
        }
    }
}
