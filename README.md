# CUI

CUI (id `craftorio_ui`) is a shared UI library for the Craftorio mods on
[Horizon](https://playhorizon.dev) (Minecraft Java Edition 26.3 in Rust).

**Status: the core works, and Knockout uses it (2026-11-28): the body screen, the K.O. screen, the HUD.** The plan is the OpenSpec change
`openspec/changes/ui-core/`. `/craftorio_ui demo` (and `demo chest`, `demo pause`, `demo body`) shows every part, for
operators.

## For a mod

There are two ways to use CUI:

- **A native mod** uses the native mod `craftorio_ui` (below). Knockout, Curios and Iron Chests do this.
- **A WebAssembly mod** builds CUI's core in (it cannot depend on a native mod). It names
  `craftorio_ui = { package = "craftorio-ui", path = "../horizon-ui" }` in its `Cargo.toml` (on wasm32 the crate has
  no `#[horizon_mod]`), and in its own `impl Hooks` it calls `cui::hooks::<name>(...)` for each name of
  `hooks::forwards(&ids)`, first, before its own code. `register` gives its ids: `Ids::of("<its mod id>")`, with
  `with_commands()` or `with_hud()` when it wants the command `/<its mod id>` or the HUD layer. A test of the mod
  checks the forwards with `hooks::missing(include_str!("lib.rs"), &ids)`. The mod copies `lang::core()` into its
  own lang files. `probes/core-host/` is a small example. The core has its own state: its HUD elements do not stack
  with another copy's.

### The native mod

List `craftorio_ui = "^0.1"` in `[dependencies]` of `horizon-mod.toml`, and call:

- on the server: `server::open`, `server::attach`, `server::set`, `server::close`, `server::hud`,
  `server::hud_remove` (the player's events come to a handler, checked);
- on the client: `client::open` (a `Screen`, which can have a name and the death screen's shade), `client::set_on`,
  `client::close_named`, `client::back`, `client::close`, `client::attach`, `client::detach`, `client::send_chat`,
  `client::hud`;
- for a container screen of the mod's own menu type: `menu::MenuLayout`.

A screen is a tree of `Node`s (`tree`), built in Rust or read from JSON. A WebAssembly mod without the core can
run `/craftorio_ui`.

## Why

Mods need real UI. Today the body menu of Knockout shows a hopper item in a chest slot as its "Take all" button.
There is no progress bar for a rescue, and there are no settings screens. Later mods (Waystones, the screens of
Grief Protection, an emote wheel) need buttons, lists, text fields, progress bars and tooltips. Each mod must not
make its own.

## What it will give

- Widgets that look like vanilla Minecraft, because they are drawn from the game's own widget sprites: button,
  text field, checkbox, slider, cycle button, label, icon, scroll area, tabs, panel, progress bar, tooltip.
- A layout: rows, columns, grids, stacks and scroll areas, with fixed, content and fill sizes.
- Screens of a mod's own, with Back and Escape.
- Widgets on a screen of the game, for example a button on a container screen.
- HUD elements, for example a progress bar over the hotbar.
- Screens that a server mod opens on a player's client. The player's clicks come back to that mod on the server.
- For WebAssembly server mods: the same screens and HUD elements through a command.

All player text is in English, Russian and Ukrainian.

It is a native mod with `side = "both"`: it goes into the server engine and into the client that Craftorio builds
(craftorio-launcher's `scripts/horizon-native-client.sh`).

We write our own code. From other UI libraries (owo-lib, LibGui, CreativeCore, YACL, Cloth Config) we take only
ideas.

## Licence

LGPL-3.0-or-later, see `LICENSE`. A mod that uses this mod's code must stay under the LGPL.
