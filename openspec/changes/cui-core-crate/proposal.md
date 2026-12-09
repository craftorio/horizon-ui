# CUI as a core crate and a thin native mod

## Why

The owner decided on 2026-12-07 that Craftorio Idols becomes one WebAssembly (wasm) mod, and that Craftorio UI
becomes a Rust crate that a mod builds in ("Idols goes WebAssembly; CUI becomes a built-in crate",
`craftorio-launcher/docs/decisions.md:1021-1026`). On the same day the owner decided that CUI also stays a native
library mod for the native mods, Knockout, Curios and Iron Chests among them ("CUI stays a native library mod too",
`craftorio-launcher/docs/decisions.md:1028-1034`).

A wasm mod cannot depend on a native mod: Horizon refuses mixed dependencies at load
(`../horizon/crates/horizon-mod-package/src/layouts.rs:119-125`, the research in
`craftorio-launcher/docs/mod-api-native-vs-wasm.md`, "Mods that use other mods"). So Idols cannot use the native
`craftorio_ui`. It must build CUI's code in. Today that is not possible:

- `src/lib.rs:71-169` is the mod itself (`#[mod_api::horizon_mod]`). A second `#[horizon_mod]` in a host mod's
  build is not possible, and the hooks are private (`mod route` at `src/lib.rs:26`).
- Every id is fixed to `craftorio_ui`: the payload ids (`src/wire.rs:12-13`), the mod screen id
  (`src/client.rs:13`, used at `src/route.rs:40`), the HUD layer (`src/hud.rs:11`), the command root
  (`src/command.rs:25-33,58`). Horizon accepts a registration only in a namespace the mod owns
  (`../horizon/crates/horizon-mod-api/src/parts/payloads.rs:38`), so a host mod cannot register `craftorio_ui:*`.

## What changes

- The crate `craftorio-ui` is the native mod `craftorio_ui` as today on every target but wasm32. On wasm32 the crate
  is the **core**: no `#[horizon_mod]`, the same public API
  (`server`, `client`, `menu`, `text`, `tree`, `event`, `layout`, `draw`, `view`, `Label`, `Node` and the others).
- The core takes its ids from the host mod: `Ids::of("<host>")` gives the payload ids `<host>:cui_s2c` and
  `<host>:cui_c2s`, the mod screen id `<host>`, the HUD layer `<host>:cui_hud` and the command root `<host>`.
  `Ids::native()` gives today's ids (`craftorio_ui:s2c`, `craftorio_ui:c2s`, `craftorio_ui`, `craftorio_ui:hud`).
- A new public module `hooks` has one free function for each hook CUI needs. The host calls them from its own
  `impl Hooks`. A list of these names (`hooks::FORWARDS`) lets the host test that it forwards each one.
- The ids also turn on the parts a host may not need: `Ids::with_commands` (`/<host> ...`) and `Ids::with_hud` (the
  HUD layer and `server::hud`). The demo (`/craftorio_ui demo`, its menu) is the native mod's only. `Ids::native()`
  has all three. (The first plan had Cargo features for this; Horizon refuses a native mod with Cargo features, so
  the spike of `idols-wasm-port` changed it: design, decisions 1 and 4.)
- The core's own text keys (`craftorio_ui.checked`, `.not_checked`, `.back`, `.close`, `.done`, `.cancel`) are
  available to the host with their texts in en, ru and uk (`lang::core()`), so that the host copies them into its own
  lang files and tests them.
- The native mod becomes a thin wrapper (`src/native.rs`) that calls `hooks::*` with `Ids::native()`. Its ids, its
  wire format, its command and its hooks stay as they are today. Knockout, Curios and Iron Chests change nothing.
- A test build `probes/core-host/` (not shipped, but in git) is a small wasm mod that builds the core in, so that a change of CUI
  can be checked for wasm without Idols.

## Non-goals

- No change of behaviour of the native `craftorio_ui`. A player sees nothing new.
- No change in Knockout, Curios, Iron Chests or any other mod that uses the native mod.
- No sharing between copies. A built-in copy has its own state: it does not stack its HUD elements with another
  copy's, and an attachment of one copy does not replace another copy's. The owner said this is not needed now
  (2026-12-07).
- No wasm build of the native mod `craftorio_ui` itself. Its dependents stay native (Knockout needs JEA, which has
  mixins: `docs/mod-api-native-vs-wasm.md`, "Our mods").
- Moving Idols is the change `idols-wasm-port` in `horizon-idols-wasm` (it replaces `idols-wasm` of `horizon-idols`). Knockout, Curios and Iron Chests do not move.
- No Horizon change.
- Publishing (a public repository, a release, Horizon's registry) is not part of this change. It is a later step,
  and it needs the owner's yes.

## Horizon

No Horizon change is needed. The plan uses only what Horizon has: a host registers in its own namespace
(`payloads.rs:38`, `hooks/register_gui_layers.rs:5`), and `#[horizon_mod]` subscribes only the hooks that the
host writes in its `impl Hooks` (`../horizon/crates/horizon-mod-api-macros/src/lib.rs:116-290`). The risk of that
last fact: a hook that the host forgets fails without a message. The `FORWARDS` list and a test in each host cover it.

## Open questions for the owner

All answered (the owner, 2026-12-07): every recommended answer below is taken.

1. **The native mod's ids.** Keep today's ids (`craftorio_ui:s2c`, `craftorio_ui:c2s`, `craftorio_ui:hud`) in the
   native mod, or move it to the new pattern (`craftorio_ui:cui_s2c` ...)? Recommended: keep them. Nothing gains
   from a rename, and "exactly as today" is easy to check.
2. **The text keys of the core.** The host copies the keys as they are (`craftorio_ui.checked` in
   `assets/craftorio_idols/lang/`), or the core uses keys of the host (`craftorio_idols.cui.checked`)? Recommended:
   keep `craftorio_ui.*`. A key is not bound to a namespace; two mods that give the same key the same text do not
   conflict, and the core needs no key table per host.
3. **The test build `probes/core-host/`.** Keep it as a wasm check of the core in this repository? Recommended: yes.
   It is small, not shipped, and it finds a wasm break in CUI before Idols does.
4. **A native mod that builds the core in.** Allow it? Recommended: no. In a native build the dependents link the
   crate of the `craftorio_ui` mod (the launcher adds that edge from `[dependencies]`,
   `craftorio-launcher/scripts/horizon-native-client.sh:112-114`), so a native host could share that copy's state
   and ids (not checked). A native mod uses the native `craftorio_ui`. The core refuses a second set of ids with a
   log line.
