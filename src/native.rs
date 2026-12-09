//! The native mod `craftorio_ui` (the feature `native-mod`): each hook is one call of `crate::hooks` with the native
//! ids (`Ids::native()`), so its ids, its wire format, its command and its hooks are as they were before the core.

use crate::ids::Ids;
use mod_api::{
    ClientHost, ClientPlayerLoggingOutEvent, ClientTickPostEvent, Flow, GuiLayerDrawEvent, Hooks, MenuClosedEvent,
    PlayerLoggedOutEvent, RegisterCommandsEvent, RegisterGuiLayersEvent, Registrar, RegistrationContext,
    RunModCommandEvent, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderBackgroundEvent, ScreenRenderForegroundEvent, ScreenRenderPostEvent, ScreenRoomEvent, ServerHost,
};

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        crate::hooks::register(r, Ids::native());
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        crate::hooks::register_commands(event);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        crate::hooks::run_mod_command(host, event)
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        crate::hooks::menu_closed(host, event);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        crate::hooks::player_logged_out(event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        crate::hooks::client_tick_post(host);
    }

    fn client_player_logging_out(&self, _host: &mut dyn ClientHost, _event: &mut ClientPlayerLoggingOutEvent) {
        crate::hooks::client_player_logging_out();
    }

    fn register_gui_layers(&self, _cx: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        crate::hooks::register_gui_layers(event);
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        crate::hooks::gui_layer_draw(host, event);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        crate::hooks::screen_render_post(host, event);
    }

    fn screen_render_background(&self, _host: &dyn ClientHost, event: &mut ScreenRenderBackgroundEvent<'_>) {
        crate::hooks::screen_render_background(event);
    }

    fn screen_render_foreground(&self, host: &dyn ClientHost, event: &mut ScreenRenderForegroundEvent<'_>) {
        crate::hooks::screen_render_foreground(host, event);
    }

    fn screen_room(&self, _host: &dyn ClientHost, event: &mut ScreenRoomEvent<'_>) {
        crate::hooks::screen_room(event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        crate::hooks::screen_mouse_button_pressed_pre(host, event)
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        crate::hooks::screen_mouse_button_released_pre(host, event)
    }

    fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
        crate::hooks::screen_mouse_dragged_pre(host, event)
    }

    fn screen_mouse_scrolled_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
        crate::hooks::screen_mouse_scrolled_pre(host, event)
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        crate::hooks::screen_key_pressed_pre(host, event)
    }

    fn screen_char_typed_pre(&self, host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
        crate::hooks::screen_char_typed_pre(host, event)
    }
}

#[cfg(test)]
mod tests {
    /// Each hook that CUI needs is forwarded: a missed one would fail in game without a message.
    #[test]
    fn every_hook_is_forwarded() {
        let missing = crate::hooks::missing(include_str!("native.rs"));
        assert!(missing.is_empty(), "native.rs does not forward {missing:?}");
        assert_eq!(crate::hooks::FORWARDS.len(), 19);
    }
}
