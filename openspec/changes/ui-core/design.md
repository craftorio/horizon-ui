# Design: Craftorio UI core

The evidence (file and line in `../horizon`) is in `../horizon-work/ui-research.md`. This file gives the decisions.

## What Horizon gives, and what is missing

Horizon gives mods (at `HORIZON_COMMIT`):

- A mod's own screen over the world: `ClientHost::mod_screen_open(mod_id)`, `mod_screen_close`, `mod_screen`. The
  screen hooks fire on it. Escape closes it. One mod screen is open at a time.
- Drawing in GUI pixels (`DrawContext`): `sprite`, `gui_nine_slice` (with the sprite's `gui.scaling`), `fill`,
  `fill_gradient`, `text`, `text_width`, `gui_tooltip`, `item_stack`, `push_clip`, `push_translation`,
  `draw_menu_background`, `blur_behind`, and `widget_button` / `widget_text_field` (the game's own button and edit
  box, with narration and controller focus).
- `client::widgets::Widgets`: a vanilla button and text field, with focus, Tab, the keyboard, the clipboard.
- All the screen input, cancellable: mouse press, release, drag, wheel, keys, characters, input method text.
- `container_mouse_input_pre` and `screen_room` for container screens.
- HUD layers of our own: `register_gui_layers`, `gui_layer_draw`.
- Typed payloads in both directions; `queue_payload_to_server` from a screen hook.
- Menus from the server: `open_menu` (a chest), `player_open_mod_menu` (with 32 KiB of extra bytes).
- Vanilla server dialogs: `player_show_dialog`, and `custom_click_action` for their buttons.

Missing: the other widgets (slider, checkbox, cycle button, list, scroll bar, tabs, progress bar), layout, a screen
stack, server-driven screens, HUD elements with an owner. The client cannot read the window id of the open menu.

## Modules

| Module | Side | Does what |
|---|---|---|
| `tree` | both | The screen as data: nodes, widgets, values, ids. serde, with a version. Tested without the game. |
| `layout` | both | The rect of each node from the screen size. Tested without the game. |
| `draw` | client | One function per widget, from the vanilla sprites. No state. |
| `widgets` | client | Focus, hover, press, drag, wheel, text editing, narration. Gives events. |
| `screens` | client | A mod's screen and the screen stack, on `mod_screen_open("craftorio_ui")`. |
| `attach` | client | Widgets on a screen of the game (a container). |
| `hud` | client | HUD elements in the layer `craftorio_ui:hud`. |
| `wire` | both | The payloads `craftorio_ui:s2c` and `craftorio_ui:c2s`. |
| `server` | server | Tokens, handlers, checks of values; the API for native mods. |
| `command` | server | `/craftorio_ui` for WebAssembly mods and operators. |
| `lang` | both | `assets/craftorio_ui/lang/` (en_us, ru_ru, uk_ua) for the library's own text. |

## The look

- Each widget uses the vanilla sprites at their atlas keys, `gui/sprites/widget/<name>`, drawn with
  `gui_nine_slice` or `sprite`. Only this long key works: `widget/<name>` and `minecraft:widget/<name>` draw nothing
  (task 1.5). The button and the text field call Horizon's `widget_button` and
  `widget_text_field`, so they are exactly vanilla's.
- Widget sprites: `button*`, `checkbox*`, `slider*`, `slider_handle*`, `scroller`, `scroller_background`, `tab*`,
  `text_field*`, `cross_button*`, `slot_frame`.
- A progress bar has no widget sprite in vanilla. It uses vanilla's boss bar sprites
  (`gui/sprites/boss_bar/<colour>_background`, `<colour>_progress`), which have colours and notches. The experience
  bar sprites (`gui/sprites/hud/experience_bar_background`, `_progress`) also work (task 1.5).
- Text is the game's font. Labels are `Text`: a translation key in the calling mod's lang files.
- Sizes follow vanilla: a button is 20 high, a gap is 4, a column of buttons is 150 or 200 wide.

## Layout

A node is a container or a widget. Containers: `Row`, `Column`, `Grid { columns }`, `Stack` (children on top of
each other), `Scroll { axis }` (clipped with `push_clip`, with a scroll bar). Each node has a width and a height:
`Fixed(px)`, `Content` (what the widget needs: the text width plus a margin), or `Fill(weight)` (a share of what is
left). Containers have padding, a gap and an alignment. The root has an anchor in the screen (centre by default).

The layout runs again when the screen size changes (`screen_init_post`, or a new `DrawContext::size()`). The
result is a rect per node, in GUI pixels. Input finds the node under the mouse from these rects.

The tree is built in code with builders, or read from JSON (`serde`). The JSON form is the wire form and the form
for the command.

## Screens and the stack

- `client::open(host, screen)` opens a screen. A screen is a tree, a title, and a handler for its events.
- If no `craftorio_ui` screen is open, it calls `mod_screen_open("craftorio_ui")`. If one is open, the new screen
  goes on top of the stack.
- Escape and the Back button close the top screen. The stack shows the one before. With an empty stack the mod
  screen closes.
- The screen hooks route to the top screen: draw in `screen_render_post`, input in the `_pre` hooks (a handled input
  sets `canceled`).
- The background is vanilla's menu background and blur (`draw_menu_background`, `blur_behind`). In the probe,
  `draw_menu_background(rect, true)` from `screen_render_post` darkened nothing that we could see: task 2.6 finds the
  right call (`screen_transparent_background`, `apply_screen_blur`, or a `fill_gradient` as vanilla's dark shade).
- A screen opens from a payload handler (`cx.client_host()`), from `client_tick_post`, and from a hook with a
  mutable host. Escape closes it (task 1.2).
- Narration needs a mutable host. A screen hook has only `&dyn ClientHost`, so `craftorio_ui` keeps the line and
  says it in the next `client_tick_post`, one tick later (task 1.8).
- Only `craftorio_ui` calls `mod_screen_open` for Craftorio's mods, so they do not fight for the one mod screen.

## Widgets on a container screen

A server mod opens a menu (for example `open_menu`) and then calls `server::attach`. The client gets
`Attach { token, owner, target, tree }`. `target` names the menu type and, if given, the title's translation key.
The client applies it to the container screen that is open and matches, or to the next one that opens within 2
seconds. Then the attach goes when that screen closes.

The widgets go in a strip under the window (the default) or in a panel on the right (`screen_room`). They draw in
`screen_render_foreground`. A press on one is cancelled in `screen_mouse_button_pressed_pre`, so the slot under it
does not get it.

The server does not need the window id from the client. It knows which menu it opened for the player, and it checks
that the menu is still open when an action comes.

## HUD elements

One HUD layer, `craftorio_ui:hud`, above `minecraft:hotbar` (`register_gui_layers`). Elements: `Progress { value,
label, colour }`, `Line { text }`, `Icon { item or sprite }`. Each has an owner (a mod id), an id, an anchor (top
centre, over the hotbar, and others) and an offset. Elements of one anchor stack, so two mods do not draw on top of
each other.

A progress element can also have a rate: the client moves the bar between two messages, so the server sends one
message a second, not one each tick. Each element has a time to live in ticks. It goes when the time ends, so a lost
"remove" does not leave it for ever.

## The wire

Two channels of `craftorio_ui`, both `optional()`, so a client without the mod can join. A mod that uses
`craftorio_ui` keeps a fallback for such a client (Knockout keeps its hopper).

Server to client (`craftorio_ui:s2c`):

```text
Open   { token, owner, tree }
Attach { token, owner, target, tree }
Set    { token, node, value }
Close  { token }
Hud    { owner, id, element, ttl_ticks }
HudRemove { owner, id }
```

Client to server (`craftorio_ui:c2s`):

```text
Action { token, node, kind, value }   // kind: Pressed, Changed, Submitted
Closed { token }
```

The tree goes as bytes of its own versioned form inside the payload, so the tree can grow without a new channel
schema. A tree has a size limit (32 KiB, as `extra` of a mod menu).

On the server, `craftorio_ui` keeps `token -> (player, owner, handler, the menu it is attached to)`. It drops an
`Action` for a token that the player does not have. It checks each value against the tree it sent: a slider value
in its range, a cycle value in its list, a text no longer than its maximum, a button that is active. A player who
leaves loses their tokens.

A click from a screen hook goes with `queue_payload_to_server`, on a later client tick.

## The API for native mods

```rust
// Client only.
craftorio_ui::client::open(host, Screen::new(title, tree).on_event(handler));

// Server.
let token = craftorio_ui::server::open(host, player, owner, tree, handler)?;
craftorio_ui::server::attach(host, player, owner, target, tree, handler)?;
craftorio_ui::server::set(host, player, token, node, value)?;
craftorio_ui::server::close(host, player, token)?;
craftorio_ui::server::hud(host, player, owner, id, element, ttl)?;
craftorio_ui::server::hud_remove(host, player, owner, id)?;
```

A handler gets the host, the player and the action. It runs on the server thread, outside `craftorio_ui`'s lock, so
it can call the game.

## WebAssembly server mods

A WebAssembly mod cannot link a native mod. It runs `/craftorio_ui` with `run_command` (the JEA probe showed that a
wasm hook can run a native mod's command):

```text
/craftorio_ui open <player> <json>
/craftorio_ui set <player> <token> <node> <json value>
/craftorio_ui close <player> <token>
/craftorio_ui hud <player> <json>
```

A widget in the JSON can have `"command": "griefprotection ui trust {player} {value}"`. When the player uses the
widget, the server runs that command as the console, with `{player}`, `{token}` and `{value}` put in. The value is
checked first, and quoted so it cannot add words to the command. `run_command_with_output` gives the token back.

For a short yes/no or a small form, a WebAssembly mod can also use vanilla dialogs (`player_show_dialog`,
`custom_click_action`) without `craftorio_ui`.

## The first users: Knockout

1. "Take all": after `open_menu`, Knockout attaches one button under the chest window. A press calls Knockout's
   handler, which takes all the items as the hopper slot does now. With `craftorio_ui` on the client, the last slot
   is a normal item slot. Without it, the hopper stays.
2. The rescue bar: while a rescue runs, Knockout sends a `Progress` element with a rate, once a second, to the
   rescuer ("Rescuing <name>") and to the downed player ("<name> is rescuing you"). It removes it when the rescue
   ends or stops. The time to live is 2 seconds.

## A later user: our own recipe viewer (JEI)

The owner's decision (2026-11-27): our own recipe viewer, a later mod, is built on `craftorio_ui`. VanillaWorld has
JEI (`content_jei-1.21.1-neoforge-19.44.0.401.jar`, with `content_jeiworldgen` and `client_JustEnoughProfessions`),
not EMI or REI. The core must not block it. So:

1. **A large scrolling item grid in a right-side panel on container screens.** The panel is an `attach` that the
   client makes itself (no server), on every container screen and the player's inventory. It takes its room with
   `screen_room`, and it adds its rect to `screen_exclusion_areas`, so other mods keep clear of it.
   - `Grid` and `Scroll` must be virtual: they lay out and draw only the visible rows. A grid of 2000 or more items
     must stay fast. A cell draws an item with `item_stack`, and its tooltip with `gui_tooltip`.
   - The grid can also page (the page arrows of vanilla's recipe book) in place of a scroll bar.
   - A search text field sits in the panel (at the top, or at the foot of the screen, as JEI). Its changes filter the
     grid at once. The field takes the keyboard only while it has the focus, so the inventory key still closes the
     screen when it does not.
2. **Keys over a hovered item.** R (recipes) and U (uses) work over an item in the panel and over a slot of the
   container screen. `craftorio_ui` gives a hook for this: the key, and the item under the mouse. Over a slot, the item
   comes from `screen_hovered_item()` or `menu.hovered_slot(host)`; over the panel, from the grid's own hit test. The
   key comes from `screen_key_pressed_pre`, which can cancel it.
3. Horizon already has an item panel of its own (`panel_items`, `panel_recipes`, `panel_search` in
   vocab/host/recipes.rs:77-183, with `PanelEvent::Key` for a key over an item). It has Horizon's look and layout. The
   recipe viewer change decides whether to use it or `craftorio_ui`. The core keeps both possible.
4. Where the recipes come from: task 1.9 checks it (see the answers below).

## Risks

1. Horizon's API changes with each update. Keep `draw` small; a test screen with every widget runs after each
   update.
2. Only Horizon's button and text field get the controller focus. A gamepad cannot click on a mod screen.
3. An attach can come before the menu opens on the client, or never match. In the checks it always came after the
   menu (task 1.3), but the wait of 2 seconds stays, because Horizon does not promise the order.
4. The state is in statics behind a lock, because the screen hooks get `&self`. Handlers run outside the lock.
5. Dependencies between native mods work in the client (task 1.1). The server engine's build (on the VM) uses the
   same `native-build`, but it is not tried yet: task 4.2 checks it.
6. The command form puts player text into a command line. The value must be quoted and checked.

## Open questions (tasks group 1 checks each one; the answers follow)

1. Does a native mod call another native mod through `[dependencies]`, in the engine and in the client of
   `horizon-native-client.sh`?
2. Can `mod_screen_open` run from a payload handler? If not, the client opens the screen in `client_tick_post`.
3. Does a payload sent just after `open_menu` come after the menu opens on the client?
4. How long does a click take through `queue_payload_to_server`?
5. Which name does `gui_nine_slice` take (`gui/sprites/widget/slider` or `widget/slider`)? The keys of the boss bar
   sprites.
6. Do our sprite widgets and Horizon's `widget_button` look the same with a resource pack that changes them?
7. Does a press on an attached button over a slot reach `screen_mouse_button_pressed_pre` before the slot?
8. Can `craftorio_ui` run a WebAssembly mod's command on a click?
9. Does the narrator speak our checkbox and slider through `narrate`?
10. Does a Horizon client know all recipes, for the later recipe viewer (task 1.9)?

## Answers of the test builds (tasks 1.1 to 1.9, 2026-11-27)

The test mods are in `probes/`: `probes/uiprobe` (native, `side = "both"`), `probes/uiprobeuser` (native, lists
`uiprobe` in `[dependencies]`), `probes/uiprobewasm` (WebAssembly, `side = "server"`) and `probes/pack` (a resource
pack with a red `widget/button` and a blue `widget/slider`). The client was built with craftorio-launcher's
`scripts/horizon-native-client.sh` (work folder `horizon-work/native-ui`, Horizon 3899847, version
`native-3899847-b599189f5e82`) and run with `horizon-ctl`: a creative world on this Mac (`run/host`), opened to LAN,
and a second client that joined it (`run/guest`). The logs are `horizon-work/native-ui/run/host.log` and
`guest.log`. The screenshots are in `horizon-work/screenshots/05-ui-checks/`. The dev server and the VM were not used.

How to run it: the build puts the client in the launcher's `versions/`, and a client there must be started by the
launcher's Play (an account). We copy the version folder out of the launcher home (`native-ui/play/`) and start it
with `horizon-ctl launch --resources <the base version's prepared resources> --game-dir run/host`.

1. **Does a native mod call another native mod through `[dependencies]`? Yes, in the client.** `uiprobeuser` has no
   Cargo dependency on `uiprobe`; the launcher added it, built both, and `libcraftorio_ui_probe_user.dylib` links
   `libcraftorio_ui_probe.dylib`. In game: `uiprobeuser: uiprobe::probe_value() = 42`, on the host and on the LAN
   guest. Not tried: the server engine's build (it runs on the VM); it uses the same `native-build`. Task 4.2 checks
   it.
2. **Can `mod_screen_open` run from a payload handler? Yes.** `cx.client_host()` gives a mutable host there:
   `mod_screen_open in the payload handler = true; mod_screen Some("uiprobe")`, on the host and on the guest
   (`1.2-screen-from-payload-handler.png`, `1.2-lan-guest-screen-from-payload-handler.png`). From
   `client_tick_post` it works too. Escape closes the screen (`screen_opening mod -> playing`).
3. **Does a payload sent just after `open_menu` come after the menu opens? Yes, in every try.** In the same server
   tick the probe called `open_menu` and then sent the attach. The client saw `screen_opening ... generic_9x3`, then
   the payload, with the screen already `inventory / minecraft:generic_9x3`; in single player (1 ms) and on the LAN
   guest (6 ms) (`1.3-lan-guest-chest-with-attached-buttons.png`). Horizon does not promise this order, so the
   2-second wait stays.
4. **How long does a click take through `queue_payload_to_server`? About one tick.** Single player: 45 and 66 ms. LAN
   guest on this Mac: 15, 24, 24 and 49 ms, from the press in a screen hook to the server's handler.
5. **Which sprite names work? Only the atlas keys `gui/sprites/widget/<name>`.** `sprite()` answered true for
   `gui/sprites/widget/{button,slider,slider_handle,checkbox,scroller,tab,text_field,slot_frame}`, and false for
   `widget/<name>` and `minecraft:widget/<name>`; `gui_nine_slice` with a short key draws nothing. The boss bar
   (`gui/sprites/boss_bar/green_background`, `green_progress`) and experience bar
   (`gui/sprites/hud/experience_bar_background`, `_progress`) sprites draw.
6. **Do our widgets follow a resource pack as vanilla's do? Yes.** With `probes/pack` on, Horizon's `widget_button`
   and our `gui_nine_slice("gui/sprites/widget/button")` are both red, and our slider is blue
   (`1.5-resource-pack-red-button-blue-slider.png`). Without the pack the two buttons look the same.
7. **Does a press on a button over a slot reach us before the slot? Yes.** The probe drew a button over slot 0 of the
   chest (`screen_render_foreground`; the rect comes from `screen.rect`, and `screen_menu().slot_boxes()` gives the
   same place) and cancelled the press in `screen_mouse_button_pressed_pre`. After it: `carried Some(None), slot 0
   Some(Some(stone))`, and the server got no `menu_clicked` for it; a press on slot 1 did reach the server
   (`menu_clicked slot 1`) (`1.6-chest-button-over-slot-and-take-all.png`).
8. **Can `craftorio_ui` run a WebAssembly mod's command on a click? Yes.** A press of "Take all" on the LAN guest
   came to the host's payload handler; `cx.server_host()` ran `uiprobewasm hit from_click`, and the wasm mod said
   `uiprobewasm hit Some("from_click") from Console { permission: Owners }` in chat, three times for three presses.
   The other way works too: `/uiprobewasm go` ran the native `/uiprobe callback`, which ran the wasm command back.
9. **Does the narrator speak our own widgets? Yes, from a mutable host.** Tab and Space on the probe checkbox:
   `narrate "Probe checkbox, focused" = Ok(())`, `"Probe checkbox: checked" = Ok(())`, and `horizon-ctl narration`
   lists both lines (`1.8-checkbox-focused-checked.png`). `horizon-ctl screen` lists only the buttons drawn with
   `widget_button`, so our other widgets are not in the game's widget list (risk 2).
10. **(Task 1.9.) Does a Horizon client know all recipes? Yes for vanilla and the content mods; not a server's data packs.** The
    client reads its own recipe table: the world's in single player, else what the server synced, else its own
    resources (`crates/horizon-client/src/game/world/world_entry.rs:248-253`;
    `crates/horizon-mod-vocab/src/host/recipes.rs:7-29`). In game: `recipes_of_type("minecraft:crafting")` gives 1266
    on the server, the host's client and the LAN guest, and `recipe_types()` gives 8 on each; the recipe book holds 1.
    `datapack_sync` sends the guest only recipes of mod types (`native_recipe_sync.rs:39-80`). So the recipe viewer
    reads recipes on the client with `recipes_of_type`. A server whose data packs add or change vanilla-type recipes
    must send them by a payload of the viewer's own: the recipe viewer change decides that.

Changes to the plan from these answers:

- The sprite keys are the long ones (see "The look").
- Narration goes through `client_tick_post` (see "Screens and the stack").
- The menu background call is checked again in task 2.6.
- The engine's dependency build is checked in task 4.2.
- No answer was no, so the design stays as it is.

## What the core build decided (group 2, 2026-11-28)

- **A packet of its own codec.** A `String` field of a typed payload takes at most 4096 bytes; the demo tree is
  about 10 KiB. `wire::Packet` writes its JSON with `str_within(.., 32 KiB)` and has its own schema leaf
  (`craftorio_ui:packet/1`).
- **Attachments that stay.** A server attachment with no menu (`server::attach(.., None, ..)`, for example on the
  pause menu) has `stay`: the client keeps it until the server closes it. One with a menu goes with the menu.
- **A screen asked for on a game screen takes its place.** `mod_screen_open` refuses while the pause menu or a
  container is open, so the client closes that screen first (`close_screen`, as Escape) and opens ours.
- **Single player pauses the server under the pause menu.** A press on a pause menu button that goes to the
  server is handled only after the player leaves the menu (it waits; nothing is lost). So a button on the pause
  menu that must act at once is a client attachment (`client::attach`) and its handler acts on the client (opens a
  client screen, sends a chat command). With the world open to LAN, or on a server, there is no pause.
- **Container screens of a mod's menu type** (`crate::menu`): `MenuLayout` gives the slots for the mod's
  `menu_screen` (with `own_background` and `own_labels`) and draws vanilla's panel and slot frames in
  `screen_render_background`, under the items. The texts and buttons are an attachment placed in the panel
  (`Place::inside`). `/craftorio_ui demo body` is the example: a menu type `craftorio_ui:demo` of 53 slots
  (`data/craftorio_ui/horizon/menu/demo.json`), four armour slots apart, 49 item slots, "Take all" and "Take
  armour". The server fills the slots with `menu_set_items`; a click on a slot comes as `menu_clicked`.
- **Two native mods share one copy.** A mod that lists `craftorio_ui` in `[dependencies]` links the same
  `libcraftorio_ui.dylib` that the game loads (checked: a static that only one mod writes is seen by the other), so
  the client's screens and the server's tokens are one set for all mods.
- **The dark shade** behind our screen is `fill_gradient` with vanilla's colours (`0xC0101010` to `0xD0101010`),
  as `Screen.renderTransparentBackground`.

## What the first users added (group 3, 2026-11-28)

- **Named screens** (`Screen::name`, `client::set_on`, `client::is_open`, `client::close_named`): a mod changes or
  closes its own screen later (Knockout's K.O. screen takes the time and the rescue from each payload). A named
  screen that is open does not open again.
- **The death screen's shade** (`Background::Death`, vanilla's `0x60500000` to `0xA0803030`) and **big labels**
  (`Kind::Label { scale }`, drawn with a scaled pose through `gui_paint`), for the K.O. screen.
- **A bar's colour can change** (`Change::Color`): the K.O. screen's bar is red for the time left and green for a
  rescue.
- **A menu's widgets go with it on the client too.** A body was opened twice in one click (the interaction comes
  for both hands), and the client still had the first attachment, whose token the server had dropped with its
  menu: "Take all" did nothing. Now the server sends `Close` for each attachment of a menu that closes, and a new
  server attachment on the same screen takes the place of an old one.
- **Two native mods share one copy of `craftorio_ui` also with a Cargo path dependency** (Knockout has
  `craftorio_ui = { package = "craftorio-ui", path = "../horizon-ui" }` for its own checks, as for JEA): the game
  loads `libcraftorio_ui.dylib` once (checked with `vmmap`).
- `tree.rs` is split (`tree_check.rs`: the JSON form and the checks), and `client.rs` (`inbox.rs`: the server's
  messages), for the limit of 400 lines.
