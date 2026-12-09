//! CUI (`craftorio_ui`): a UI library for the Craftorio mods, with the look of vanilla Minecraft.
//!
//! - Pure parts, tested without the game: `tree` (a screen as data), `event` (events and changes, the server's
//!   checks), `layout` (rows, columns, grids, stacks, scroll areas), `state` (focus, scroll, drags, input).
//! - The client: `draw` (each widget from the game's sprites), `fields` (Horizon's text fields), `view` (a tree on
//!   the screen), `client` (the API, the screen stack, the attachments), `route` (the screen hooks), `hud`.
//! - Both sides: `wire` (the two payload channels), `ids` (their ids). The server: `server` (the API), `command`
//!   (`/craftorio_ui`), `demo` (`/craftorio_ui demo`).
//! - `hooks`: the hooks as functions; `native` (every target but wasm32) is the native mod that calls them.
//!
//! Two ways to use CUI:
//!
//! - A native mod lists `craftorio_ui` in `[dependencies]` of its `horizon-mod.toml` and calls `client::*` and
//!   `server::*`. A WebAssembly mod that does not build CUI in runs `/craftorio_ui`.
//! - A WebAssembly mod builds the core in (on wasm32 the crate has no `#[horizon_mod]`): it forwards each hook of
//!   `hooks::forwards(&ids)` with `ids = Ids::of("<its mod id>")` and copies `lang::core()` into its lang files.
//!
//! The crate has no Cargo features: Horizon refuses a native mod with them (`E_NATIVE_FEATURES`). The parts a host
//! uses are in its `Ids` (`with_commands`, `with_hud`).

pub mod client;
mod command;
#[cfg(not(target_arch = "wasm32"))]
pub mod demo;
#[cfg(not(target_arch = "wasm32"))]
pub mod demo_body;
pub mod draw;
pub mod event;
mod fields;
pub mod hooks;
pub mod hud;
pub mod ids;
mod inbox;
pub mod lang;
#[cfg(test)]
mod lang_tests;
pub mod layout;
pub mod menu;
#[cfg(not(target_arch = "wasm32"))]
mod native;
mod route;
pub mod scroll;
pub mod server;
pub mod state;
#[cfg(test)]
mod tests;
pub mod text;
pub mod tree;
pub mod tree_check;
pub mod view;
mod widget_command;
pub mod wire;

pub use client::Screen;
pub use event::{Action, Change, Event, Value};
pub use hud::{Anchor, Hud};
pub use ids::Ids;
/// The native mod and its entry point: `#[horizon_mod]` gives the function `hooks()` beside `Mod`, and the native
/// build calls it at the crate root. A function and the module `hooks` have different namespaces, so both are here.
#[cfg(not(target_arch = "wasm32"))]
pub use native::{Mod, hooks};
pub use tree::{Align, BarColor, Group, Kind, Label, Node, Size, Style};
pub use view::Place;
pub use wire::Target;
