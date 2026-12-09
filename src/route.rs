//! The screen hooks' way to the views: the `craftorio_ui` mod screen (the top of the stack) and the attachments of
//! the game screen that is open. The handlers run after the lock is let go.

use crate::client::{Background, CLIENT, Client, Opened, Source, deliver, narrate, send};
use crate::state::Input;
use crate::view::{Place, View};
use crate::wire::ToServer;
use mod_api::{ClientHost, DrawContext, Flow, ScreenView};

/// What to do after the lock: give events to a source, say a line.
struct After {
    source: Source,
    input: Input,
    line: Option<String>,
}

fn finish(host: &dyn ClientHost, after: Vec<After>) -> Flow {
    let mut handled = false;
    for a in after {
        handled |= a.input.handled;
        if let Some(line) = a.line {
            narrate(line);
        }
        deliver(host, &a.source, a.input.events);
    }
    if handled { Flow::Cancel } else { Flow::Continue }
}

fn after(host: &dyn ClientHost, view: &View, source: &Source, input: Input) -> After {
    let line = input.narrate.and_then(|i| view.narration(host, i));
    After {
        source: source.clone(),
        input,
        line,
    }
}

/// Whether our mod screen is the one open.
fn ours(host: &dyn ClientHost, screen: &ScreenView<'_>) -> bool {
    screen.id == "mod" && crate::ids::mod_id().is_some_and(|id| host.mod_screen() == Some(id))
}

/// The attachments of the open screen, and whether this hook draws them: a container screen's in the foreground
/// (under the carried stack and the tooltips), the others after the screen.
fn matching<'a>(c: &'a mut Client, screen: &ScreenView<'_>) -> impl Iterator<Item = &'a mut crate::client::Attached> {
    let (id, menu) = (screen.id.to_owned(), screen.menu.map(str::to_owned));
    c.attached
        .iter_mut()
        .filter(move |a| a.target.matches(&id, menu.as_deref()))
}

/// `screen_render_post`: our screen, and the attachments of screens without a menu.
pub fn render_post(host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    let mut c = CLIENT.lock().unwrap();
    if ours(host, screen)
        && let Some(top) = c.stack.last_mut()
    {
        draw_screen(host, draw, top, screen.mouse);
    }
    if screen.menu.is_none() {
        draw_attached(host, draw, &mut c, screen);
    }
}

/// `screen_render_foreground`: the attachments of container screens.
pub fn render_foreground(host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    if screen.menu.is_some() {
        draw_attached(host, draw, &mut CLIENT.lock().unwrap(), screen);
    }
}

fn draw_screen(host: &dyn ClientHost, draw: &mut dyn DrawContext, top: &mut Opened, mouse: [f32; 2]) {
    let [w, h] = draw.size();
    // vanilla's shade behind a screen over the world (`Screen.renderTransparentBackground`)
    let (upper, lower) = match top.background {
        Background::Shade => (0xC010_1010, 0xD010_1010),
        // vanilla's `DeathScreen.render`
        Background::Death => (0x6050_0000, 0xA080_3030),
    };
    draw.fill_gradient([0.0, 0.0, w, h], upper, lower);
    let r = top.view.place(host, draw, [0.0, 0.0, w, h], Place::CENTER);
    if let Some(title) = &top.title {
        let y = if r[1] >= 30.0 { r[1] - 16.0 } else { 15.0 };
        crate::draw::centered_at(
            draw,
            &crate::text::resolve(&host, title),
            w / 2.0,
            y,
            crate::draw::WHITE,
        );
    }
    top.view.draw(draw, host, mouse);
    top.view.tooltip(draw, host, mouse);
}

fn draw_attached(host: &dyn ClientHost, draw: &mut dyn DrawContext, c: &mut Client, screen: &ScreenView<'_>) {
    let mut views: Vec<&mut View> = Vec::new();
    for a in matching(c, screen) {
        a.view.place(host, draw, screen.rect, a.place);
        a.view.draw(draw, host, screen.mouse);
        views.push(&mut a.view);
    }
    for v in views {
        v.tooltip(draw, host, screen.mouse);
    }
}

/// Runs `f` on our top screen (when it is open) and on each attachment of the screen, the first that takes the
/// input ends it.
fn each(host: &dyn ClientHost, screen: &ScreenView<'_>, mut f: impl FnMut(&mut View) -> Input) -> Flow {
    let mut out = Vec::new();
    {
        let mut c = CLIENT.lock().unwrap();
        if ours(host, screen)
            && let Some(top) = c.stack.last_mut()
        {
            let input = f(&mut top.view);
            let done = input.handled;
            out.push(after(host, &top.view, &top.source, input));
            if done {
                drop(c);
                return finish(host, out);
            }
        }
        for a in matching(&mut c, screen) {
            let input = f(&mut a.view);
            let done = input.handled;
            out.push(after(host, &a.view, &a.source, input));
            if done {
                break;
            }
        }
    }
    finish(host, out)
}

pub fn pressed(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32, modifiers: u32) -> Flow {
    let at = screen.mouse;
    each(host, screen, |v| v.press(host, at, button, modifiers))
}

pub fn released(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> Flow {
    each(host, screen, |v| v.release(button))
}

pub fn dragged(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> Flow {
    let at = screen.mouse;
    each(host, screen, |v| v.dragged(host, at, button))
}

pub fn scrolled(host: &dyn ClientHost, screen: &ScreenView<'_>, dy: f64) -> Flow {
    let at = screen.mouse;
    each(host, screen, |v| v.wheel(at, dy))
}

pub fn key(host: &dyn ClientHost, screen: &ScreenView<'_>, key: &str, modifiers: u32) -> Flow {
    if key == "key.keyboard.escape" && ours(host, screen) {
        let mut c = CLIENT.lock().unwrap();
        if c.stack.len() > 1 {
            let closed = c.stack.pop();
            drop(c);
            if let Some(Opened {
                source: Source::Server(token),
                ..
            }) = closed
            {
                send(host, &ToServer::Closed { token });
            }
            return Flow::Cancel;
        }
        return Flow::Continue;
    }
    each(host, screen, |v| {
        if v.state.focus.is_some() {
            v.key(host, key, modifiers)
        } else {
            Input::default()
        }
    })
}

pub fn char_typed(host: &dyn ClientHost, screen: &ScreenView<'_>, c: char) -> Flow {
    each(host, screen, |v| v.char_typed(host, c))
}

/// `screen_room`: the room the attachments of a container screen ask for on its right.
pub fn room(screen: &ScreenView<'_>) -> f32 {
    let mut c = CLIENT.lock().unwrap();
    matching(&mut c, screen).map(|a| a.room).fold(0.0, f32::max)
}
