//! CUI (`craftorio_ui`): a UI library for the Craftorio mods, with the look of vanilla Minecraft.
//!
//! - Pure parts, tested without the game: `tree` (a screen as data), `event` (events and changes, the server's
//!   checks), `layout` (rows, columns, grids, stacks, scroll areas), `state` (focus, scroll, drags, input).
//! - The client: `draw` (each widget from the game's sprites), `fields` (Horizon's text fields), `view` (a tree on
//!   the screen), `client` (the API, the screen stack, the attachments), `route` (the screen hooks), `hud`.
//! - Both sides: `wire` (the two payload channels). The server: `server` (the API), `command` (`/craftorio_ui`),
//!   `demo` (`/craftorio_ui demo`).
//!
//! A native mod lists `craftorio_ui` in `[dependencies]` of its `horizon-mod.toml` and calls `client::*` and
//! `server::*`. A WebAssembly mod runs `/craftorio_ui`.

pub mod client;
mod command;
pub mod demo;
pub mod demo_body;
pub mod draw;
pub mod event;
mod fields;
pub mod hud;
mod inbox;
#[cfg(test)]
mod lang_tests;
pub mod layout;
pub mod menu;
mod route;
pub mod scroll;
pub mod server;
pub mod state;
#[cfg(test)]
mod tests;
pub mod text;
pub mod tree;
pub mod tree_check;
pub mod view;
pub mod wire;

pub use client::Screen;
pub use event::{Action, Change, Event, Value};
pub use hud::{Anchor, Hud};
pub use tree::{Align, BarColor, Group, Kind, Label, Node, Size, Style};
pub use view::Place;
pub use wire::Target;

use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientTickPostEvent, Flow, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement,
    Hooks, IPayloadContext, MenuClosedEvent, PayloadId, PlayerLoggedOutEvent, RegisterCommandsEvent,
    RegisterGuiLayersEvent, Registrar, RegistrationContext, RunModCommandEvent, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderBackgroundEvent, ScreenRenderForegroundEvent,
    ScreenRenderPostEvent, ScreenRoomEvent, ServerHost,
};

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
    inbox::received(&*host, message);
    Ok(())
}

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.menu_part(demo_body::MENU, demo_body::DemoMenu);
        let mut payloads = r.payload_handlers();
        let mut view = payloads.registrar("1").optional();
        let to_client = view.play_to_client_typed::<wire::Packet>(PayloadId(wire::S2C.into()), from_server);
        let _ = server::TO_CLIENT.set(to_client);
        let _ = view.play_to_server_typed::<wire::Packet>(PayloadId(wire::C2S.into()), server::received);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        command::register(event);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        command::run(host, event)
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        server::menu_closed(host, event.uuid, event.window);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::logged_out(event.player);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        client::tick(host);
    }

    fn client_player_logging_out(&self, _host: &mut dyn ClientHost, _event: &mut ClientPlayerLoggingOutEvent) {
        client::reset();
    }

    fn register_gui_layers(&self, _cx: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer {
            id: hud::LAYER.into(),
            placement: GuiLayerPlacement::Above("minecraft:hotbar".into()),
        });
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer == hud::LAYER {
            client::CLIENT.lock().unwrap().huds.draw(&mut *event.draw, host);
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        route::render_post(host, &mut *event.draw, event.screen);
    }

    fn screen_render_background(&self, _host: &dyn ClientHost, event: &mut ScreenRenderBackgroundEvent<'_>) {
        if event.screen.menu == Some(demo_body::MENU) {
            let [x, y, _, _] = event.screen.rect;
            demo_body::layout().draw_background(&mut *event.draw, [x, y]);
        }
    }

    fn screen_render_foreground(&self, host: &dyn ClientHost, event: &mut ScreenRenderForegroundEvent<'_>) {
        route::render_foreground(host, &mut *event.draw, event.screen);
    }

    fn screen_room(&self, _host: &dyn ClientHost, event: &mut ScreenRoomEvent<'_>) {
        event.right = event.right.max(route::room(event.screen));
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        route::pressed(host, event.screen, event.button, event.modifiers)
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        route::released(host, event.screen, event.button)
    }

    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        route::dragged(host, event.screen, event.button)
    }

    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        route::scrolled(host, event.screen, event.scroll[1])
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        route::key(host, event.screen, event.key, event.modifiers)
    }

    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        route::char_typed(host, event.screen, event.c)
    }
}
