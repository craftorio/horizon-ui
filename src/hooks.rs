//! The hooks of CUI as free functions. The native mod (`native.rs`) calls them from its `impl Hooks`; a mod that
//! builds the core in calls them from its own `impl Hooks`, with its own ids:
//!
//! ```ignore
//! fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
//!     craftorio_ui::hooks::register(r, craftorio_ui::Ids::of("craftorio_idols"));
//!     // then the host's own registrations
//! }
//! fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
//!     craftorio_ui::hooks::screen_char_typed_pre(host, event)
//! }
//! ```
//!
//! `#[horizon_mod]` subscribes only the hooks that the host writes, so a missed forward fails without a message (a
//! widget draws but does not click). `FORWARDS` lists the names that this build needs; a host tests its source
//! with `missing`. The host calls CUI first, then its own code, and does not act on an input event that CUI
//! cancelled.

use crate::ids::Ids;
use crate::{client, route, server, wire};
use mod_api::{
    ClientHost, Flow, IPayloadContext, MenuClosedEvent, PayloadId, PlayerLoggedOutEvent, Registrar,
    ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderForegroundEvent, ScreenRenderPostEvent, ScreenRoomEvent, ServerHost,
};

/// The names of the functions of this module that the host must call, by the features of this build: 14 always,
/// 2 for `commands`, 2 for `hud`, 1 for `demo`.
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
    #[cfg(feature = "commands")]
    "register_commands",
    #[cfg(feature = "commands")]
    "run_mod_command",
    #[cfg(feature = "hud")]
    "register_gui_layers",
    #[cfg(feature = "hud")]
    "gui_layer_draw",
    #[cfg(feature = "demo")]
    "screen_render_background",
];

/// The names of `FORWARDS` that `source` (the host's `impl Hooks`) does not call as `hooks::<name>(`. A host's
/// test: `assert!(craftorio_ui::hooks::missing(include_str!("lib.rs")).is_empty())`.
pub fn missing(source: &str) -> Vec<&'static str> {
    FORWARDS
        .iter()
        .copied()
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
    #[cfg(feature = "demo")]
    r.menu_part(crate::demo_body::MENU, crate::demo_body::DemoMenu);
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

#[cfg(feature = "commands")]
pub fn register_commands(event: &mut mod_api::RegisterCommandsEvent<'_>) {
    crate::command::register(event);
}

#[cfg(feature = "commands")]
pub fn run_mod_command(host: &mut dyn ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> Flow {
    crate::command::run(host, event)
}

/// `register_gui_layers`: the HUD layer, over the hotbar.
#[cfg(feature = "hud")]
pub fn register_gui_layers(event: &mut mod_api::RegisterGuiLayersEvent<'_>) {
    let Some(ids) = crate::ids::ids() else { return };
    event.layers.push(mod_api::GuiLayer {
        id: ids.hud_layer.clone(),
        placement: mod_api::GuiLayerPlacement::Above("minecraft:hotbar".into()),
    });
}

#[cfg(feature = "hud")]
pub fn gui_layer_draw(host: &dyn ClientHost, event: &mut mod_api::GuiLayerDrawEvent<'_>) {
    if crate::ids::ids().is_some_and(|ids| event.layer == ids.hud_layer) {
        client::CLIENT.lock().unwrap().huds.draw(&mut *event.draw, host);
    }
}

/// `screen_render_background`: the slot frames of the demo menu.
#[cfg(feature = "demo")]
pub fn screen_render_background(event: &mut mod_api::ScreenRenderBackgroundEvent<'_>) {
    if event.screen.menu == Some(crate::demo_body::MENU) {
        let [x, y, _, _] = event.screen.rect;
        crate::demo_body::layout().draw_background(&mut *event.draw, [x, y]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_by_features() {
        let expected = 14
            + 2 * usize::from(cfg!(feature = "commands"))
            + 2 * usize::from(cfg!(feature = "hud"))
            + usize::from(cfg!(feature = "demo"));
        assert_eq!(FORWARDS.len(), expected, "{FORWARDS:?}");
        #[cfg(not(any(feature = "commands", feature = "hud", feature = "demo")))]
        assert_eq!(FORWARDS.len(), 14);
        #[cfg(all(feature = "commands", feature = "hud", feature = "demo"))]
        assert_eq!(FORWARDS.len(), 19);
    }

    #[test]
    fn missing_names_each_forward() {
        assert_eq!(missing(""), FORWARDS.to_vec());
        let all: String = FORWARDS.iter().map(|n| format!("hooks::{n}(x);\n")).collect();
        assert!(missing(&all).is_empty());
        let without = all.replace("hooks::screen_mouse_button_released_pre(", "");
        assert_eq!(missing(&without), vec!["screen_mouse_button_released_pre"]);
    }
}
