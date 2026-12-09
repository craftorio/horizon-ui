# AGENTS.md

CUI (`craftorio_ui`): a shared UI library for the Craftorio mods on Horizon (Minecraft 26.3
in Rust, our fork `craftorio/horizon`). A native mod with `side = "both"`: in the server engine and in Craftorio's
client. Other native mods use it through `[dependencies]` in their `horizon-mod.toml`. A WebAssembly mod builds the
same crate in as the **core** (OpenSpec change `cui-core-crate`): on wasm32 there is no native mod, the host forwards
its hooks to `hooks::*` and gives its own ids (`Ids::of`). WebAssembly server mods without the core use its command.

**Status: the core works, and Knockout uses it.** The plan is the OpenSpec change
`openspec/changes/ui-core/`. The research is `../horizon-work/ui-research.md`.

## Layout

- Without the game, tested in `src/tests/`: `tree.rs` (a screen as data), `tree_check.rs` (its JSON form, its checks), `event.rs`
  (events, changes, the server's checks), `layout.rs`, `state.rs` and `scroll.rs` (focus, scroll, drags, input).
- The client: `draw.rs` (each widget from the game's sprites), `fields.rs` (Horizon's text fields), `text.rs` (labels
  in the player's language), `view.rs` (a tree on the screen, `Place`), `client.rs` (the API, the stack, the work
  done in `client_tick_post`), `inbox.rs` (the server's messages), `route.rs` (the screen hooks), `hud.rs`, `menu.rs` (container screens of a mod's
  menu type).
- Both sides: `wire.rs`. The server: `server.rs` (the API, tokens, checks), `command.rs` (`/craftorio_ui`).
- `demo.rs`, `demo_body.rs`: `/craftorio_ui demo` (not on wasm32). `lib.rs`: the modules and re-exports only.
- The core: `ids.rs` (the ids and parts of a copy), `hooks.rs` (each hook as a function, `forwards`, `missing`),
  `lang.rs` (the core's text keys for a host), `widget_command.rs` (the command of a widget). `native.rs`: the native
  mod, each hook one call of `hooks::*` with `Ids::native()` (not on wasm32).
- No Cargo features: Horizon refuses a native mod with them (`E_NATIVE_FEATURES`). Use `cfg(target_arch = "wasm32")`
  or the parts in `Ids`. `make check` also runs clippy for `wasm32-unknown-unknown`.
- `probes/`: the test builds of tasks group 1 of ui-core (local, not in git). `probes/core-host/` is in git: a
  WebAssembly mod with the core built in, a check of the core on wasm. None is shipped; the build copies only `src`,
  `assets` and `data`.

## The look

- The look is vanilla Minecraft: the game's own widget sprites (`gui/sprites/widget/button` and the others), drawn
  with their `gui.scaling` metadata, and the game's font (the owner's decision, 2026-11-27). A resource pack that
  changes a vanilla widget changes ours too.
- Do not draw our own pixel art here. The launcher's pixel-art buttons are for the launcher only.
- Do not add a theme of our own without the owner's decision.

## Building and testing

- The client with the mod: craftorio-launcher's `scripts/horizon-native-client.sh`. The server engine:
  `craftorio/horizon-server`'s build. Its `mods.toml` is the one list of native mods for both.
- Build against the Horizon commit in `HORIZON_COMMIT`. A mod that uses `craftorio_ui` builds against the same
  commit.
- `HORIZON_UPSTREAM_COMMIT`: the plain upstream Horizon commit (gitlab.com/horizon-rust/horizon) that the GitHub
  releases of the mods with CUI built in are made for (the owner, 2026-12-10). Their `scripts/ci-sources.sh` checks
  that it is the same as theirs. Use no call that only our fork has.
- `../horizon` is read only: keep it clean. Do not commit, stash or leave files there.
- Test in scratch homes (a work folder under `../horizon-work/`), not in the user's `~/.local/craftorio` and not on
  the dev server, until a task says to ship.
- In game: `horizon-ctl` of the build folder runs single player, and a second client can join it over LAN.
  Take screenshots of each widget and each screen you change.

## Rules

- All documentation is in Simplified English (in the spirit of ASD-STE100): `AGENTS.md`, `README.md`, `openspec/`,
  doc comments and comments in code, commit messages. Short sentences, one idea in each. Common words, and one word
  for one thing. Active voice. No idioms.
- Text that players see is in en, ru and uk: `assets/craftorio_ui/lang/en_us.json`, `ru_ru.json`, `uk_ua.json`. A
  mod that uses this library gives its own text in its own lang files, as translation keys.
- No Rust file is longer than 400 lines (as in the other Craftorio mods).
- The server has the authority. The client only says what the player did. The server checks each value it gets.
- Commit only when asked. Never add `Co-Authored-By` (or any other AI attribution line) to commit messages.
  `make hooks` (or `git config core.hooksPath .githooks`) once per clone: `commit-msg` rejects such a line.

## Work by OpenSpec

Make changes through [OpenSpec](https://github.com/Fission-AI/OpenSpec) where you can (the owner's rule,
2026-11-27):

- A change of behaviour starts as an OpenSpec change in `openspec/changes/<change-id>/`: `proposal.md` (why, what,
  non-goals), `design.md` when the how needs a decision, `tasks.md`, and the spec deltas (`/opsx:propose`, or
  `openspec change` and the files by hand). Agree the proposal with the owner before the code.
- Do the work by its tasks (`/opsx:apply`), and tick each task when it is done.
- When the change is shipped, archive it (`/opsx:archive`): its spec deltas go into `openspec/specs/`, which says
  what the project does now.
- `openspec validate --strict` before a commit of a change.
- A small fix (a typo, a one-line bug, a version bump) needs no change.
- `openspec/` and `.claude/` (the `/opsx` commands, made by `openspec init --tools claude`) are committed; only
  `.claude/settings.local.json` stays local.

## Agents

`.claude/agents/` has the agents `researcher` (Sonnet), `spec-writer` and `coder` (Opus). They follow
`../craftorio-launcher/docs/agent-rules.md`; craftorio-launcher's `scripts/agents-sync.sh` keeps them the same everywhere.
