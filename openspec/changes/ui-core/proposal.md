# Craftorio UI: the core

## Why

Mods of Craftorio need real UI. Today they have none of their own:

- The body menu of Knockout shows a hopper item in the last chest slot. It is named "Take all", and a click on it
  takes all the items (`craftorio/horizon-knockout`, `src/game/menu.rs`). It does not look like a button.
- A rescue in Knockout has no progress bar. The players see seconds on the action bar.
- No mod has a settings screen.
- Later mods need buttons, lists, text fields, progress bars and tooltips: Waystones, the screens of Grief
  Protection, an emote wheel for JEA.

Each mod must not make its own UI code. So one mod gives the UI to all (the owner's decision, 2026-11-27: "Craftorio
UI", id `craftorio_ui`, a separate repository `craftorio/horizon-ui`, like the other mods).

Horizon already gives mods the base (see `../horizon-work/ui-research.md`): a mod's own screen
(`mod_screen_open`), drawing with vanilla sprites and nine-slice, all the screen input, HUD layers, a vanilla
button and text field (`client::widgets`), and typed payloads. It has no other widgets, no layout, no screen stack,
and no way for a server mod to open a screen and get its clicks. That is what this change adds.

## What changes

A new native mod, Craftorio UI (id `craftorio_ui`), with `side = "both"` and no mixin:

- **The look is vanilla** (the owner's decision, 2026-11-27). Each widget is drawn from the game's own widget
  sprites (`gui/sprites/widget/button`, `slider`, `checkbox`, `scroller`, `tab`, `text_field` and the others) with
  their `gui.scaling` metadata, and with the game's font. The button and the text field are Horizon's own
  (`widget_button`, `widget_text_field`). Not our pixel art from the launcher.
- **Widgets:** button, text field, checkbox, slider, cycle button, label, icon (an item or a sprite), scroll area
  with a scroll bar, tabs, panel, progress bar, tooltip. Focus, Tab order, the keyboard, the mouse wheel, narration.
- **Layout:** rows, columns, grids, stacks and scroll areas. Sizes are fixed, from the content, or a share of what
  is left. Padding, gaps, alignment. The defaults are vanilla's sizes.
- **Screens:** a mod opens a screen of its own on the client. A screen can open over another; Back and Escape go to
  the one before.
- **Widgets on a screen of the game:** for example a button under a container window, or a panel on its right.
- **HUD elements:** a progress bar with a label, a text line, an icon, in a HUD layer of `craftorio_ui`. Each
  element has an owner, an id and a time to live.
- **Server-driven screens:** a server mod opens a screen, puts widgets on a container screen, or shows a HUD
  element on a player's client. It changes one value later without a new screen. The player's clicks and values come
  back to that mod on the server. The server checks each value.
- **For native mods:** a Rust API through `[dependencies] craftorio_ui` in `horizon-mod.toml`.
- **For WebAssembly server mods:** the command `/craftorio_ui`, with a screen as JSON. Each widget can name a command
  that the server runs when the player uses it. Only the console and operators can run `/craftorio_ui`.
- **The first user, Knockout:** a real "Take all" button on the body menu, and a rescue progress bar on the HUD for
  the rescuer and for the downed player. The changes to Knockout are in its own repository; this change gives the
  API and checks it with Knockout.

The research (`../horizon-work/ui-research.md`) gives the evidence and the design. design.md and the specs come from
it.

## Non-goals

- Our own look or themes. No pixel art of our own, no dark mode, no colours of our own for widgets.
- A UI editor, or screens from a resource pack.
- Config screens with an option model (as YACL). Later, in its own change, on top of this core.
- Widgets in vanilla server dialogs. A WebAssembly mod can use dialogs without `craftorio_ui`.
- A WebAssembly client part. Our WebAssembly mods are server only.
- Controller (gamepad) clicks on a mod screen. Horizon does not send them to mod screens.
- Mixins. If the mod API is not enough, we ask Horizon's maintainers first.
- Animations of widgets.
