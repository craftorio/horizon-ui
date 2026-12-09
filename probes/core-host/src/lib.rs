//! CUI core probe (`craftorio_cui_probe`): a WebAssembly mod that builds the CUI core in (task 4.1 of the OpenSpec
//! change cui-core-crate). Not shipped. It forwards each hook of `craftorio_ui::hooks::forwards` with its own ids,
//! and puts one button under each vanilla chest that a player opens. A press says a line in the player's chat.
//!
//! A change of CUI that breaks the core on WebAssembly breaks this build first, before Idols.

// Not `use craftorio_ui::hooks`: on a native target it also brings the native mod's `hooks()` function, which
// collides with the one that `#[horizon_mod]` writes here.
use craftorio_ui as cui;
use craftorio_ui::{Event, Ids, Kind, Label, Node, Place, Style, Target, server};
use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientTickPostEvent, ContainerOpenedEvent, Flow, Hooks, MenuClosedEvent,
    PlayerLoggedOutEvent, Registrar, RegistrationContext, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderForegroundEvent, ScreenRenderPostEvent, ScreenRoomEvent, ServerHost, Text,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const ID: &str = "craftorio_cui_probe";
const CHEST: &str = "minecraft:generic_9x3";

/// The token of each player's chest button: a new chest closes the old one.
static TOKENS: Mutex<Option<HashMap<u128, u32>>> = Mutex::new(None);

/// The button under a chest: a press says a line in chat.
fn attach_button(host: &mut dyn ServerHost, player: u128) {
    let old = TOKENS.lock().unwrap().get_or_insert_with(HashMap::new).remove(&player);
    if let Some(token) = old {
        let _ = server::close(host, player, token);
    }
    let button = Node::new(Kind::Button {
        label: Label::text("CUI core probe"),
        style: Style::Normal,
    })
    .id("probe");
    let handler: server::Handler = Arc::new(|host: &mut dyn ServerHost, player: u128, event: &Event| {
        if let Some(handle) = host.player(player) {
            let line = format!("{ID}: {} {:?}", event.node, event.action);
            let _ = handle.tell(host, Text::literal(line));
        }
    });
    let target = Target::menu(CHEST);
    match server::attach(host, player, ID, None, target, Place::BELOW, 0.0, button, Some(handler)) {
        Ok(token) => {
            TOKENS
                .lock()
                .unwrap()
                .get_or_insert_with(HashMap::new)
                .insert(player, token);
        }
        Err(e) => {
            if let Some(handle) = host.player(player) {
                let _ = handle.tell(host, Text::literal(format!("{ID}: no button: {e:?}")));
            }
        }
    }
}

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        cui::hooks::register(r, Ids::of(ID));
    }

    fn container_opened(&self, host: &mut dyn ServerHost, event: &mut ContainerOpenedEvent<'_>) -> Flow {
        if event.kind == CHEST {
            attach_button(host, event.player);
        }
        Flow::Continue
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        cui::hooks::menu_closed(host, event);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        TOKENS
            .lock()
            .unwrap()
            .get_or_insert_with(HashMap::new)
            .remove(&event.player);
        cui::hooks::player_logged_out(event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        cui::hooks::client_tick_post(host);
    }

    fn client_player_logging_out(&self, _host: &mut dyn ClientHost, _event: &mut ClientPlayerLoggingOutEvent) {
        cui::hooks::client_player_logging_out();
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        cui::hooks::screen_render_post(host, event);
    }

    fn screen_render_foreground(&self, host: &dyn ClientHost, event: &mut ScreenRenderForegroundEvent<'_>) {
        cui::hooks::screen_render_foreground(host, event);
    }

    fn screen_room(&self, _host: &dyn ClientHost, event: &mut ScreenRoomEvent<'_>) {
        cui::hooks::screen_room(event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        cui::hooks::screen_mouse_button_pressed_pre(host, event)
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        cui::hooks::screen_mouse_button_released_pre(host, event)
    }

    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        cui::hooks::screen_mouse_dragged_pre(host, event)
    }

    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        cui::hooks::screen_mouse_scrolled_pre(host, event)
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        cui::hooks::screen_key_pressed_pre(host, event)
    }

    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        cui::hooks::screen_char_typed_pre(host, event)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_hook_is_forwarded() {
        let ids = craftorio_ui::Ids::of(super::ID);
        let missing = craftorio_ui::hooks::missing(include_str!("lib.rs"), &ids);
        assert!(missing.is_empty(), "lib.rs does not forward {missing:?}");
        assert_eq!(craftorio_ui::hooks::forwards(&ids).len(), 14);
    }
}
