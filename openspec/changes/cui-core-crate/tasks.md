# Tasks: CUI as a core crate and a thin native mod

Each task ends with its check. `make check` (`scripts/max-lines.sh`, `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo clippy --lib --target wasm32-unknown-unknown`)
passes after each task. (The first plan had Cargo features and `--no-default-features`; the spike changed it:
design, decisions 1 and 4.) Files are at most 400 lines. Long shell work goes into a script in your own scratchpad
subfolder, run with a short `bash <file>`. Builds go to the shared target `../horizon-work/cargo-target`.

"In game" means: a scratch home under `../horizon-work/`, the client that
`craftorio-launcher/scripts/horizon-native-client.sh` builds with `../horizon-ui` and the mods named in the task, a
fresh world, an operator player. After each launch and join, check `horizon-ctl screen`; on `"missing-mods"` (or a
disconnect after the join) use the same build on both sides or a fresh world; a script stops with a message that
names the mods and never waits silently. Screenshots go to `../horizon-work/screenshots/159-idols-wasm/` with the
prefix `cui-`.

## 1. Before the work

- [x] 1.1 Do task 1 (the spike) of `idols-wasm-port` in `../horizon-idols-wasm` first (it replaces the old
      `idols-wasm` of `../horizon-idols`; another agent did it). Stop if it finds a blocker of the core on wasm;
      report it to the owner with a fix. Check: the spike's table is in
      `../horizon-idols-wasm/openspec/changes/idols-wasm-port/design.md` ("Spike result", commit `89328e0`). Result:
      the core runs in a wasm mod. One blocker of this plan: a native mod cannot have Cargo features
      (`E_NATIVE_FEATURES`). Fix, with no Horizon change: no features; the native mod on every target but wasm32,
      the parts in the ids (design, decisions 1 and 4; the main session passed it on, 2026-12-09).

## 2. The ids

- [x] 2.1 `src/ids.rs`: `Ids`, `Ids::of`, `Ids::native`, the `OnceLock`, `ids()`; a second set is refused with a log
      line. Check: unit tests for `Ids::of("craftorio_idols")` (four ids), `Ids::native()` (today's four ids, written
      out in the test), and a second set kept out.
- [x] 2.2 `wire.rs`, `client.rs`, `route.rs`, `hud.rs`: read the ids in place of `S2C`, `C2S`, `MOD_ID` and `LAYER`.
      Check: `grep -n '"craftorio_ui' src` finds only `ids.rs`, the demo and log lines; the tests pass.
- [x] 2.3 `command.rs`: the command root is the host's mod id. Check: a test of the usage lines with
      `Ids::native()` gives the same six lines as today (`src/command.rs:25-33`).

## 3. Hooks and features

- [x] 3.1 `src/hooks.rs`: one function for each hook of `src/lib.rs:72-168` (design, decision 3), `FORWARDS` and
      `forwards(&ids)` by the parts of the ids. Make `route`, `inbox` and the payload handlers reachable from it, not public. Check: `cargo test`;
      a test that `forwards(&Ids::of(..))` has 14 names and `forwards(&Ids::native())` 19 (the count is in the test,
      with the list).
- [x] 3.2 Changed after the spike: no Cargo features (Horizon refuses them in a native mod). `#[cfg(not(target_arch =
      "wasm32"))]` on `native.rs`, `demo.rs`, `demo_body.rs` and the demo's hook; `Ids::with_commands`, `Ids::with_hud`
      and `UiError::NoHud` (design, decision 4). Check: `cargo clippy --lib --target wasm32-unknown-unknown -- -D
      warnings` passes; tests of the parts (`ids.rs`, `hooks.rs`, `command.rs`).
- [x] 3.3 `src/native.rs`: the `#[horizon_mod]` impl, each hook one call of `hooks::*` with `Ids::native()`, not on
      wasm32; `src/lib.rs` keeps only the modules and the re-exports. Check: a test reads `src/native.rs` and
      finds a call for each name of `forwards(&Ids::native())`; `git diff` shows no change of behaviour in
      `server.rs`, `client.rs`, `view.rs`, `draw.rs` other than the ids.
- [x] 3.4 `src/lang.rs`: `lang::core()` from the crate's lang files, without `craftorio_ui.demo.*`. Check: a test
      that it has six keys in en, ru and uk, and that `src/view.rs`'s keys are among them.

## 4. Checks of the wasm core

- [x] 4.1 `probes/core-host/`: a small wasm mod (`craftorio_cui_probe`, not shipped) with
      `craftorio-ui` (no command, no HUD), all forwards, and one `server::attach` on a vanilla chest. Build it
      with `cargo horizon-mod build --wasm` as `craftorio-launcher/scripts/horizon-mods.sh` does (staged in
      `../horizon/target/craftorio-mods/`). Check: the `.hmod` builds; its `mod.wasm` size is in the report.
      Result (2026-12-09): it builds; `mod.wasm` 14.5 MB, the `.hmod` 3.3 MB. The probe is in git (`.gitignore`).
- [x] 4.2 In game: the native client with `craftorio_ui` and the probe's `.hmod` in the home's `horizon-mods/`. Open a
      chest: the probe's button is on it and clicks; `/craftorio_ui demo` still opens. Check: screenshots
      `cui-probe-chest.png`, `cui-demo.png`.
      Result (2026-12-09): the button is under the chest, and a click says `craftorio_cui_probe: probe Pressed` in
      chat (the server's handler, through `craftorio_cui_probe:cui_c2s`; `cui-probe-chest-clicked.png`). The demo
      opens. No "Mods are missing". The probe's button stays (it attaches with no window), so it also shows on
      `/craftorio_ui demo chest`: each copy has its own attachments, as the design says.

## 5. The native mod as today

- [x] 5.1 Build Knockout, Curios and Iron Chests against this checkout, with no change in their repositories. Check:
      `cargo build` (and their `make check`) in each passes; `git status` is clean in each.
      Result (2026-12-09): `make check` passes in Knockout, Curios, Iron Chests and the native Idols; no file
      changed. The native client build with CUI, JEA, Knockout, Curios and Iron Chests passes (no `E_NATIVE_FEATURES`).
- [x] 5.2 In game with `craftorio_ui`, Knockout, Curios and Iron Chests: Knockout's body menu (take armour), the Curios
      screen, an iron chest's sort button, `/craftorio_ui demo` (every widget, the HUD bar, the demo chest). Check:
      screenshots `cui-knockout-body.png`, `cui-curios.png`, `cui-ironchest.png`, `cui-demo-hud.png`; each works as
      before.
      Result (2026-12-09): the body menu shows "Take all" and "Take armour", and "Take all" moves the items
      (`cui-knockout-body.png`, `cui-knockout-body-taken.png`); "Take armour" was off, as the body had no armour, so it
      was not pressed. The Curios screen (key G) draws its panel and slots. The plan was wrong about Iron Chests: it
      has no sort button; it uses only `menu::MenuLayout` for its screen, and that screen draws as before
      (`cui-ironchest.png`). `/craftorio_ui demo`, `demo chest` and a HUD bar by `/craftorio_ui hud` work
      (`cui-demo.png`, `cui-demo-chest.png`, `cui-demo-hud.png`). Not checked: the K.O. screen of a downed player and
      its "Give up" button, and `demo body`, `demo pause`.

## 6. Documents

- [x] 6.1 `AGENTS.md` and `README.md`: two ways to use CUI (the native mod for native mods; the core with
      the crate as it is for a wasm mod, with the forwards and the lang copy). Check: the text is there; no
      file over 400 lines.
- [x] 6.2 `craftorio-launcher/docs/mod-api-native-vs-wasm.md`, "A shared library as a built-in crate": what the build
      proved (the `#[horizon_mod]` only off wasm32, no Cargo features in a native mod, the module size). Check: the lines are there.

## 7. At the end

- [x] 7.1 `make check` (with the wasm32 clippy); `openspec validate cui-core-crate --strict`. Check: all pass.
- [ ] 7.2 Shipping is the main session's: the new `craftorio_ui` goes out with `idols-wasm-port`, in one engine and client
      release (`make horizon-release` in craftorio-launcher), and it is checked on the dev server with Knockout and
      Idols. Publishing (a public repository, a release, Horizon's registry) is a later step that needs the owner's yes.
