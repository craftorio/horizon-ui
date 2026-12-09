# Design: CUI as a core crate and a thin native mod

## Facts

- The native mod is one crate, `craftorio-ui` (`Cargo.toml:2`), with `horizon-mod.toml` at the root. Its dependents
  name it as `craftorio_ui = { package = "craftorio-ui", path = "../horizon-ui" }` (Idols: `../horizon-idols/Cargo.toml:15`;
  Knockout, Curios and Iron Chests the same way) and as `craftorio_ui` in `[dependencies]` of `horizon-mod.toml`.
- They use these paths: `craftorio_ui::server::{attach, set, close, hud, hud_remove, Handler}`,
  `craftorio_ui::client::{self, Background, Screen}`, `craftorio_ui::menu::{MenuLayout, SlotGrid, SLOT, HOTBAR_BELOW}`,
  `craftorio_ui::draw::{panel, slot}`, `craftorio_ui::text::{resolve, Lang}` and the re-exports of `src/lib.rs:38-43`
  (a grep of `horizon-knockout/src`, `horizon-curios/src`, `horizon-ironchest/src`, `horizon-idols/src`).
- The hooks of the mod are `src/lib.rs:72-168`: `register` (the demo menu part and the two payload channels,
  `:73-80`), `register_commands`, `run_mod_command`, `menu_closed`, `player_logged_out`, `client_tick_post`,
  `client_player_logging_out`, `register_gui_layers`, `gui_layer_draw`, `screen_render_post`,
  `screen_render_background` (the demo only, `:123-128`), `screen_render_foreground`, `screen_room`, and the six
  input hooks (`:138-168`). The payload handlers (`from_server` at `src/lib.rs:55-66`, `server::received` at
  `src/server.rs:209`) run through the registrations of `register`, not through a hook.
- State is in statics: `server::SERVER` and `server::TO_CLIENT` (`src/server.rs:44-45`), `client::CLIENT` and
  `client::QUEUE` (`src/client.rs:106,117`).
- Ids fixed to `craftorio_ui`: `wire::S2C`, `wire::C2S` (`src/wire.rs:12-13`), `client::MOD_ID` (`src/client.rs:13`,
  used at `src/client.rs:272,291,294,303,321,349,352` and `src/route.rs:40`), `hud::LAYER` (`src/hud.rs:11`), the
  command root (`src/command.rs:25-33,58`), the demo menu `craftorio_ui:demo` (`src/demo_body.rs:15`) and its
  owner strings (`src/demo.rs:134,155,167,205,235`, `src/demo_body.rs:150,156`). The payload schema leaf
  `craftorio_ui:packet/1` (`src/wire.rs:33`) is a schema name, not a registration.
- Text keys used by the code: `craftorio_ui.checked` and `craftorio_ui.not_checked` (`src/view.rs:187-189`). The
  lang files also have `back`, `close`, `done`, `cancel` for mods, and the `demo.*` keys
  (`assets/craftorio_ui/lang/en_us.json`).
- Horizon: a payload id must be in the mod's own namespace (`../horizon/crates/horizon-mod-api/src/parts/payloads.rs:38`,
  `owned_declaration_id`); a GUI layer id is `<mod id>:<path>` (`hooks/register_gui_layers.rs:5`); `#[horizon_mod]`
  subscribes only the hooks written in the host's `impl Hooks` (`horizon-mod-api-macros/src/lib.rs:116-290`); mods
  run in priority order, then in dependency order (`docs/modding/src/concepts/hooks-and-the-host.md:13`).
- Horizon's native build carries a local crate only under `src/`, with only `.rs` and `.toml` files, and the local
  crate must name the SDK at one fixed path (`docs/modding/src/how-to/native-mods/01-the-mods-crate.md:72-85`). Our
  native staging rewrites the API path of the root `Cargo.toml` only (`craftorio-launcher/scripts/horizon-native-client.sh:110`).

## Decision 1: one crate; the native mod on every target but wasm32

Options:

- **A. One crate `craftorio-ui`, feature `native-mod` (default on).** The wrapper (`src/native.rs`, the
  `#[horizon_mod]` impl) compiles only with the feature. A host uses `default-features = false`.
- **B. Two crates: the root stays the native mod, the core is a local crate under `src/core/`.** The root re-exports
  the core.
- **C. One crate `craftorio-ui`, no Cargo features. `src/native.rs` and the demo compile only when the target is not
  `wasm32` (`#[cfg(not(target_arch = "wasm32"))]`).** A WebAssembly host names the crate as it is.

The first choice was A. **Changed after the spike (2026-12-09): the choice is C.** The spike of `idols-wasm-port`
(task 1, `../horizon-idols-wasm/openspec/changes/idols-wasm-port/design.md`, "Spike result") found that Horizon's
launcher refuses a native mod with a non-empty `[features]` table (`E_NATIVE_FEATURES`,
`../horizon/launcher/src/native_mods/prebuilt.rs:94-100`): A broke a native client build. B does not help: a local
crate follows the same manifest rules, and it needs our native staging to rewrite a second API path
(`horizon-native-client.sh:110`, `horizon-server/build/chain.sh:77`). C needs no Horizon change and no build script
change. The spike also found:

- `#[horizon_mod]` in the dependency gives `rust-lld: duplicate symbol: __horizon_mod_hooks` in a wasm host. C has
  no `#[horizon_mod]` on wasm32.
- An `impl Hooks` without the macro does not compile (`E0046 missing subscribed`). The core gives its hooks as
  plain functions (decision 3).

Reasons for one crate (A and C):

- The owner's decision names the core crate `craftorio-ui` (`decisions.md:1030-1031`). The package name stays, so the
  dependents' `Cargo.toml` lines stay unchanged.
- One crate is one set of statics in each build: the native mod and a built-in copy never meet in one binary
  (a wasm host is its own module).

What C costs: a native mod cannot build the core in (it would get the native mod too). This was not allowed anyway
(open question 4). And on a native target the crate root has the native mod's function `hooks()` beside the module
`hooks` (the native build calls `<crate>::hooks`): a host calls `cui::hooks::<name>(...)` by its path, because
`use craftorio_ui::hooks` brings the function too and collides with the host's own `hooks()`.

## Decision 2: ids come from the host, set once

```rust
pub struct Ids { mod_id, s2c, c2s, hud_layer: String, commands, hud, demo: bool }
impl Ids {
    pub fn of(host: &str) -> Ids;           // host, host:cui_s2c, host:cui_c2s, host:cui_hud; no parts
    pub fn with_commands(self) -> Ids;      // the command /<host>
    pub fn with_hud(self) -> Ids;           // the HUD layer
    pub fn native() -> Ids;                 // craftorio_ui, craftorio_ui:s2c, craftorio_ui:c2s, craftorio_ui:hud;
}                                           // command, HUD and (not on wasm32) the demo
```

- `hooks::register(r, ids)` keeps the ids in a `OnceLock` and registers the two payload channels with them, in the
  same way as today (`registrar("1").optional()`, `src/lib.rs:75-79`). The client sends with the host's `c2s`
  (today `wire::c2s()` at `src/client.rs:243`).
- The mod screen id, the HUD layer and the command root read the ids. The `wire::S2C`/`C2S` and `client::MOD_ID`
  constants go; `wire::s2c()` and `wire::c2s()` read the ids.
- A second `register` with other ids keeps the first ids and logs one line (open question 4 of the proposal).
- A call before `register` (none is expected: `register` is the first hook) does nothing and logs once. It does not
  fall back to `Ids::native()`: a silent wrong id is worse than a missed call.
- The owner string of `server::open` and `server::attach` stays the host's own argument, as today.
- The demo keeps `craftorio_ui:demo` and the owner `craftorio_ui`: its data file
  (`data/craftorio_ui/horizon/menu/demo.json`) is in the native mod only. Only `Ids::native()` turns it on, and it
  is not compiled on wasm32.

## Decision 3: hooks as free functions, and a list of them

`pub mod hooks` has one function for each hook of `src/lib.rs:72-168`, with the same arguments as the hook, so that
a forward is one line:

| Function | Part |
|---|---|
| `register(r, ids)` | always |
| `menu_closed(host, event)`, `player_logged_out(event)` | always |
| `client_tick_post(host)`, `client_player_logging_out()` | always |
| `screen_render_post`, `screen_render_foreground`, `screen_room` | always |
| `screen_mouse_button_pressed_pre`, `..._released_pre`, `screen_mouse_dragged_pre`, `screen_mouse_scrolled_pre`, `screen_key_pressed_pre`, `screen_char_typed_pre` (each gives a `Flow`) | always |
| `register_commands(event)`, `run_mod_command(host, event) -> Flow` | `Ids::commands` |
| `register_gui_layers(event)`, `gui_layer_draw(host, event)` | `Ids::hud` |
| `screen_render_background(event)`; `register` also adds the demo menu part | `Ids::demo` (not on wasm32) |

`hooks::FORWARDS` is the list of the 14 names that every host needs; `hooks::forwards(&ids)` adds the names of the
parts that `ids` turns on (19 in the native mod). A host's test reads its own `src/lib.rs` and finds a call
`hooks::<name>(` for each name (`hooks::missing(source, &ids)`). The native wrapper has the same test. Reason: a missed
forward fails with no message (a widget draws but does not click).

Order inside a host's hook: the host calls `hooks::*` first, then its own code. This is today's order: CUI's hooks
run before its dependents' (dependency order, `hooks-and-the-host.md:13`). A host whose own input hook can cancel
must not act on an event that `hooks::*` cancelled (it returns `Flow::Cancel` at once).

## Decision 4: parts, not features

First plan: the Cargo features `native-mod`, `commands`, `hud`, `demo`. **Changed after the spike (2026-12-09):** a
native mod cannot have Cargo features (decision 1). The parts are in the ids, at run time:

- `Ids::of(host)` has no command and no HUD. `with_commands()` and `with_hud()` turn them on; the host then forwards
  their hooks too (`hooks::forwards`).
- Without the command, `register_commands` registers nothing and `run_mod_command` gives `Flow::Continue`.
- Without the HUD, `register_gui_layers` adds no layer, and `server::hud` and `server::hud_remove` give
  `UiError::NoHud` (a new variant), so a host cannot send a HUD element that its client does not draw. The HUD code
  is compiled in all the same (the first plan did not compile it); the module size was not a problem in the spike.
- The native mod (`Ids::native()`) has all three parts, as today.

The command of a widget (`Node::command`, run by the server when the player uses the widget) is not part of
`/craftorio_ui`, and every copy needs it. Its helpers (`fill`, `quote`, `uuid`) moved from `command.rs` to
`src/widget_command.rs`. `make check` also runs `cargo clippy --lib --target wasm32-unknown-unknown`, the core as a
WebAssembly host builds it.

## Decision 5: the text keys

`lang::core()` gives the core's keys with their texts, without the `craftorio_ui.demo.*` keys.

Changed in the work (the coder, 2026-12-09): the texts are a table in `src/lang.rs`, not `include_str!` of
`assets/craftorio_ui/lang/*.json`. The native build may compile `src/` without `assets/` beside it, and a missing
file would break the native mod. A test keeps the table the same as the lang files.

The host copies them into its lang files (Idols: its `tools/lang.py`) and tests that each key is there with the same text. The keys stay `craftorio_ui.*` (open question 2).

## What a built-in copy loses

- Its HUD elements do not stack with another copy's (each copy has its own layer). Idols has no HUD.
- An attachment of one copy does not replace another copy's on the same screen. Idols attaches only to its own
  menus.
- Input is cancel-first: the copy that owns the widget under the mouse cancels the event, so two copies do not act
  on one click (`docs/mod-api-native-vs-wasm.md`, "A shared library as a built-in crate").

## Risks

- Wasm build gaps of the core (the payload codec at `src/wire.rs:23-35`, the statics without atomics, the module
  size): the spike of `idols-wasm-port` and `probes/core-host/` check them.
- A refactor changes the native behaviour: the wire ids are fixed by a test, and the in-game checks run Knockout,
  Curios, Iron Chests and `/craftorio_ui demo` with the new build.
