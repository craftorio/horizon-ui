# Tasks

## 1. Check the open questions first (small test builds)

The test mods go in `probes/` of this repository. Build the client with craftorio-launcher's
`scripts/horizon-native-client.sh` in a work folder under `../horizon-work/` (not the user's `~/.local/craftorio`),
and run it with `horizon-ctl`: single player, and a second client over LAN. Do not use the dev server here.

- [x] 1.1 Two native probe mods: `uiprobe` has a public function, `uiprobeuser` lists it in `[dependencies]` and
      calls it from a hook. Does it build and run in the client and in the engine? (open question 1)
- [x] 1.2 `mod_screen_open` from a payload handler, and from `client_tick_post`. Which one opens the screen?
      (open question 2)
- [x] 1.3 `open_menu` and a payload in the same server tick: log the order in which the client gets them, in single
      player and on the LAN guest. (open question 3)
- [x] 1.4 Log the client tick and the server tick of one click sent with `queue_payload_to_server`. (open question 4)
- [x] 1.5 Draw `gui/sprites/widget/slider`, `widget/slider`, the checkbox, the scroller, the tab and the boss bar
      sprites with `gui_nine_slice` and `sprite`; take a screenshot; and one more with a resource pack that changes
      them. Which keys work? Do they look as vanilla's own? (open questions 5 and 6)
- [x] 1.6 A button drawn over a slot of a chest screen: does `screen_mouse_button_pressed_pre` get the press before
      the slot, and does a cancel keep the slot unchanged? (open question 7)
- [x] 1.7 A WebAssembly server probe runs a native probe's command, and the native probe runs the wasm probe's command
      back. (open question 8)
- [x] 1.8 The narrator on: does `narrate` speak a probe checkbox on focus and on change? (open question 9)
- [x] 1.9 For the later recipe viewer (our own JEI, on `craftorio_ui`): does a Horizon client know all recipes? Vanilla
      1.21.2+ sends only the recipe book. Read Horizon's source (file and line), and log `recipes_of_type` and
      `recipe_types` on the server, on the single-player client and on a LAN guest. Must the server send recipes by
      payload, or is `datapack_sync` enough?
- [x] 1.10 Write the answers into design.md, with the screenshots and logs. Change the plan where an answer is no.

## 2. The core

- [x] 2.1 The repository: `Cargo.toml`, `horizon-mod.toml` (native, `side = "both"`, no mixin), `Makefile`
      (`make check`, `make hooks`), `scripts/max-lines.sh`, `.githooks/pre-commit`, `rustfmt.toml`.
- [x] 2.2 `tree`: nodes, widgets, values, ids, the JSON form with a version, the checks; tests without the game.
- [x] 2.3 `layout`: rows, columns, grids, stacks, scroll areas; fixed, content and fill sizes; tests without the game.
- [x] 2.4 `draw`: one function per widget from the vanilla sprites; button and text field through Horizon's widgets.
      Checked by the screenshots of the demo, not by unit tests: a drawing needs a whole `ClientHost` (the
      language, the items), which a test cannot make in a few lines.
- [x] 2.5 `widgets`: focus, Tab, keys, hover, press, drag, wheel, text editing, narration; tests without the game.
- [x] 2.6 `screens`: open, the stack, Back and Escape, the routing of the screen hooks; the dark shade of vanilla
      (`fill_gradient`, as `renderTransparentBackground`); narration from `client_tick_post`; a screen asked for on a
      game screen (the pause menu) takes its place.
- [x] 2.7 `wire` and `server`: the two channels (optional), tokens, handlers, the checks of values, a player who
      leaves.
- [x] 2.8 `attach`: widgets on a container screen, under the window or in a panel (`screen_room`); the wait of 2
      seconds.
- [x] 2.9 `hud`: the layer `craftorio_ui:hud`, the elements, anchors and stacking, the time to live, the rate.
- [x] 2.10 `command`: `/craftorio_ui open|set|close|hud` for operators and the console; widget commands with the
      value checked and quoted.
- [x] 2.11 `lang`: `assets/craftorio_ui/lang/en_us.json`, `ru_ru.json`, `uk_ua.json`.
- [x] 2.12 A test screen (`/craftorio_ui demo`) with every widget; screenshots of it at GUI scale 2 and 4, and in each
      language. Also `/craftorio_ui demo chest|pause|body`: buttons under a chest, a button on the pause menu, and a
      container screen of a mod's menu type (`crate::menu`, the way of Knockout's body screen).

## 3. The first users (in Knockout's repository: its change `ui-screens`)

- [x] 3.1 Knockout lists `craftorio_ui` in `[dependencies]` (and as a path dependency for its checks).
- [x] 3.2 The body screen: Knockout's menu type `knockout:body` (`menu::MenuLayout`), the armour slots apart, the
      texts and the buttons "Take all" and "Take armour" (a server attachment); the chest menu with the hopper only
      for a client without `craftorio_ui`.
- [x] 3.3 The rescue bar for the rescuer and the downed player, and the HUD of a downed player, in en, ru and uk.
- [x] 3.4 The K.O. screen (the owner's change of 2026-11-27, in place of "Give up" with a confirm): it opens when the
      player goes down, in the look of the death screen; "Give up" runs `/giveup`; Esc closes it; the pause menu
      button "Unconscious…" opens it again.

## 4. Checks and shipping

- [x] 4.1 `make check`; `openspec validate --strict ui-core`.
- [ ] 4.2 Add `craftorio_ui` to `mods.toml` of `craftorio/horizon-server` (before `knockout`); build the engine and
      the clients (Mac, Windows); check that the engine's build links `[dependencies]` between native mods (task
      1.1 checked only the client); deploy to the dev server; read the log.
- [ ] 4.3 In game on the dev server, two players: the demo screen; "Take all" on a body; a rescue with the bar on
      both clients; a player without `craftorio_ui` can still join and use the body menu. Say who checked it.
- [ ] 4.4 Record the decision (a shared UI library, the vanilla look) in craftorio-launcher's `docs/decisions.md`
      when the owner agrees the proposal.
- [ ] 4.5 Archive the change (`/opsx:archive`).
