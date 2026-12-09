//! The hooks of CUI as free functions. The native mod (`native.rs`) calls them from its `impl Hooks`; a mod that
//! builds the core in calls them from its own `impl Hooks`, with its own ids:
//!
//! ```ignore
//! use craftorio_ui as cui; // not `use craftorio_ui::hooks`: see below
//! fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
//!     cui::hooks::register(r, cui::Ids::of("craftorio_idols"));
//!     // then the host's own registrations
//! }
//! fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
//!     cui::hooks::screen_char_typed_pre(host, event)
//! }
//! ```
//!
//! `#[horizon_mod]` subscribes only the hooks that the host writes, so a missed forward fails without a message (a
//! widget draws but does not click). `forwards(ids)` lists the names that the host needs: `FORWARDS` always, and
//! more for the parts its ids turn on. A host tests its source with `missing`. The host calls CUI first, then its
//! own code, and does not act on an input event that CUI cancelled.
//!
//! On a native target the crate root also has the native mod's function `hooks()` (the native build calls it
//! there). `use craftorio_ui::hooks` brings that function too, and it collides with the host's own `hooks()` that
//! `#[horizon_mod]` writes: call `cui::hooks::<name>(...)` by its path.

use crate::ids::Ids;
use crate::{client, route, server, wire};
use mod_api::{
    ClientHost, Flow, IPayloadContext, MenuClosedEvent, PayloadId, PlayerLoggedOutEvent, Registrar,
    ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderForegroundEvent, ScreenRenderPostEvent, ScreenRoomEvent, ServerHost,
};

/// The names of the functions of this module that every host must call (14).
pub const FORWARDS: &[&str] = &[
    "register",
    "menu_closed",
    "player_logged_out",
    "client_tick_post",
    "client_player_logging_out",
    "screen_render_post",
    "screen_render_foreground",
    "screen_room",
    "screen_mouse_button_pressed_pre",
    "screen_mouse_button_released_pre",
    "screen_mouse_dragged_pre",
    "screen_mouse_scrolled_pre",
    "screen_key_pressed_pre",
    "screen_char_typed_pre",
];
/// The forwards of the command (`Ids::with_commands`).
pub const COMMAND_FORWARDS: &[&str] = &["register_commands", "run_mod_command"];
/// The forwards of the HUD layer (`Ids::with_hud`).
pub const HUD_FORWARDS: &[&str] = &["register_gui_layers", "gui_layer_draw"];
/// The forward of the demo (the native mod only).
pub const DEMO_FORWARDS: &[&str] = &["screen_render_background"];

/// The names of the functions of this module that a host with `ids` must call: 14, 2 more for the command, 2 for
/// the HUD, 1 for the demo (19 in the native mod).
pub fn forwards(ids: &Ids) -> Vec<&'static str> {
    let mut names = FORWARDS.to_vec();
    for (on, more) in [
        (ids.commands, COMMAND_FORWARDS),
        (ids.hud, HUD_FORWARDS),
        (ids.demo, DEMO_FORWARDS),
    ] {
        if on {
            names.extend_from_slice(more);
        }
    }
    names
}

/// The names of `forwards(ids)` that `source` (the host's `impl Hooks`) does not call as `hooks::<name>(`. A host's
/// test: `assert!(craftorio_ui::hooks::missing(include_str!("lib.rs"), &ids).is_empty())`.
pub fn missing(source: &str, ids: &Ids) -> Vec<&'static str> {
    forwards(ids)
        .into_iter()
        .filter(|name| !source.contains(&format!("hooks::{name}(")))
        .collect()
}

/// The client gets a message from the server.
fn from_server(packet: wire::Packet, cx: &mut dyn IPayloadContext) -> Result<(), String> {
    let message = match wire::unpack::<wire::ToClient>(&packet) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("craftorio_ui: a bad message from the server is dropped: {e}");
            return Ok(());
        }
    };
    let host = cx.client_host().map_err(|e| format!("{e:?}"))?;
    crate::inbox::received(&*host, message);
    Ok(())
}

/// `register`: keeps the ids (the first set only) and registers the two payload channels with them.
pub fn register(r: &mut dyn Registrar, ids: Ids) {
    let ids = crate::ids::set(ids);
    #[cfg(not(target_arch = "wasm32"))]
    if ids.demo {
        r.menu_part(crate::demo_body::MENU, crate::demo_body::DemoMenu);
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1").optional();
    let to_client = view.play_to_client_typed::<wire::Packet>(PayloadId(ids.s2c.clone()), from_server);
    let _ = server::TO_CLIENT.set(to_client);
    let _ = view.play_to_server_typed::<wire::Packet>(PayloadId(ids.c2s.clone()), server::received);
}

pub fn menu_closed(host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
    server::menu_closed(host, event.uuid, event.window);
}

pub fn player_logged_out(event: &mut PlayerLoggedOutEvent<'_>) {
    server::logged_out(event.player);
}

pub fn client_tick_post(host: &mut dyn ClientHost) {
    client::tick(host);
}

pub fn client_player_logging_out() {
    client::reset();
}

pub fn screen_render_post(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    route::render_post(host, &mut *event.draw, event.screen);
}

pub fn screen_render_foreground(host: &dyn ClientHost, event: &mut ScreenRenderForegroundEvent<'_>) {
    route::render_foreground(host, &mut *event.draw, event.screen);
}

pub fn screen_room(event: &mut ScreenRoomEvent<'_>) {
    event.right = event.right.max(route::room(event.screen));
}

pub fn screen_mouse_button_pressed_pre(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    route::pressed(host, event.screen, event.button, event.modifiers)
}

pub fn screen_mouse_button_released_pre(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
) -> Flow {
    route::released(host, event.screen, event.button)
}

pub fn screen_mouse_dragged_pre(host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
    route::dragged(host, event.screen, event.button)
}

pub fn screen_mouse_scrolled_pre(host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    route::scrolled(host, event.screen, event.scroll[1])
}

pub fn screen_key_pressed_pre(host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    route::key(host, event.screen, event.key, event.modifiers)
}

pub fn screen_char_typed_pre(host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    route::char_typed(host, event.screen, event.c)
}

pub fn register_commands(event: &mut mod_api::RegisterCommandsEvent<'_>) {
    crate::command::register(event);
}

pub fn run_mod_command(host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> Flow {
    crate::command::run(host, event)
}

/// `register_gui_layers`: the HUD layer, over the hotbar.
pub fn register_gui_layers(event: &mut mod_api::RegisterGuiLayersEvent<'_>) {
    let Some(ids) = crate::ids::ids().filter(|i| i.hud) else {
        return;
    };
    event.layers.push(mod_api::GuiLayer {
        id: ids.hud_layer.clone(),
        placement: mod_api::GuiLayerPlacement::Above("minecraft:hotbar".into()),
    });
}

pub fn gui_layer_draw(host: &dyn ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
    if crate::ids::ids().is_some_and(|ids| ids.hud && event.layer == ids.hud_layer) {
        client::CLIENT.lock().unwrap().huds.draw(&mut *event.draw, host);
    }
}

/// `screen_render_background`: the slot frames of the demo menu.
#[cfg(not(target_arch = "wasm32"))]
pub fn screen_render_background(event: &mut mod_api::ScreenRenderBackgroundEvent<'_>) {
    let demo = crate::ids::ids().is_some_and(|i| i.demo);
    if demo && event.screen.menu == Some(crate::demo_body::MENU) {
        let [x, y, _, _] = event.screen.rect;
        crate::demo_body::layout().draw_background(&mut *event.draw, [x, y]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_by_parts() {
        assert_eq!(FORWARDS.len(), 14);
        assert_eq!(forwards(&Ids::of("craftorio_idols")), FORWARDS);
        assert_eq!(forwards(&Ids::of("x").with_hud()).len(), 16);
        assert_eq!(forwards(&Ids::of("x").with_commands().with_hud()).len(), 18);
        let native = forwards(&Ids::native());
        assert_eq!(native.len(), 19, "{native:?}");
        assert_eq!(native.last(), Some(&"screen_render_background"));
    }

    #[test]
    fn missing_names_each_forward() {
        let ids = Ids::native();
        assert_eq!(missing("", &ids), forwards(&ids));
        let all: String = forwards(&ids).iter().map(|n| format!("hooks::{n}(x);\n")).collect();
        assert!(missing(&all, &ids).is_empty());
        let without = all.replace("hooks::screen_mouse_button_released_pre(", "");
        assert_eq!(missing(&without, &ids), vec!["screen_mouse_button_released_pre"]);
        // a host without the HUD needs no HUD forwards
        assert!(missing(&all.replace("hooks::gui_layer_draw(", ""), &Ids::of("x")).is_empty());
    }
}
