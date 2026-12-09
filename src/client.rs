//! The client side: the public API for mods, the screen stack, the attachments, the HUD elements, and the work that
//! needs a mutable host (open the mod screen, narrate, send chat), done in `client_tick_post`.

use crate::event::{Change, Event};
#[cfg(feature = "hud")]
use crate::hud::{Hud, Huds};
use crate::tree::{Label, Node};
use crate::view::{Place, View};
use crate::wire::{self, Target, ToServer};
use mod_api::{ClientHost, Narration, PayloadBytes, Text};
use std::sync::{Arc, LazyLock, Mutex};

/// A server attachment that matches no screen for this long is dropped.
const ATTACH_WAIT_MS: u64 = 2000;

/// What a mod does with the events of its screen or attachment. It runs in a screen hook, so it has a shared host;
/// to open or close screens it calls `open`, `back`, `close` and `send_chat` of this module, which act a tick later.
pub type Handler = Arc<dyn Fn(&dyn ClientHost, &Event) + Send + Sync>;

/// A screen of a mod, on the client only.
pub struct Screen {
    pub title: Option<Label>,
    pub root: Node,
    pub handler: Option<Handler>,
    /// A name of the mod's own, to change or close this screen later (`set_on`, `close_named`, `is_open`). A screen
    /// with a name that is open already does not open again.
    pub name: Option<String>,
    pub background: Background,
}

/// What is behind a screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Background {
    /// Vanilla's dark shade over the world.
    #[default]
    Shade,
    /// The red shade of vanilla's death screen.
    Death,
}

impl Screen {
    pub fn new(root: Node) -> Self {
        Screen {
            title: None,
            root,
            handler: None,
            name: None,
            background: Background::Shade,
        }
    }
    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.into());
        self
    }
    pub fn background(mut self, background: Background) -> Self {
        self.background = background;
        self
    }
    pub fn title(mut self, title: Label) -> Self {
        self.title = Some(title);
        self
    }
    pub fn on_event(mut self, handler: impl Fn(&dyn ClientHost, &Event) + Send + Sync + 'static) -> Self {
        self.handler = Some(Arc::new(handler));
        self
    }
}

/// Who gets the events of a view.
#[derive(Clone)]
pub(crate) enum Source {
    Local(Option<Handler>),
    /// A server's screen: the events go back with its token.
    Server(u32),
}

pub(crate) struct Opened {
    pub view: View,
    pub title: Option<Label>,
    pub source: Source,
    pub name: Option<String>,
    pub background: Background,
}

pub(crate) struct Attached {
    pub key: String,
    pub target: Target,
    pub place: Place,
    pub room: f32,
    pub view: View,
    pub source: Source,
    pub made: u64,
    pub seen: bool,
    /// A server attachment that stays until the server closes it.
    pub stay: bool,
}

#[derive(Default)]
pub(crate) struct Client {
    pub stack: Vec<Opened>,
    pub attached: Vec<Attached>,
    #[cfg(feature = "hud")]
    pub huds: Huds,
}

pub(crate) static CLIENT: LazyLock<Mutex<Client>> = LazyLock::new(Default::default);

pub(crate) enum Deferred {
    Open(Box<Opened>),
    Back,
    Close,
    CloseNamed(String),
    Chat(String),
    Narrate(String),
}

static QUEUE: Mutex<Vec<Deferred>> = Mutex::new(Vec::new());

pub(crate) fn defer(d: Deferred) {
    QUEUE.lock().unwrap().push(d);
}

/// Opens a screen over the world, or over the `craftorio_ui` screen that is open (Escape goes back to it).
pub fn open(screen: Screen) {
    let Screen {
        title,
        root,
        handler,
        name,
        background,
    } = screen;
    let view = View::new(root);
    defer(Deferred::Open(Box::new(Opened {
        view,
        title,
        source: Source::Local(handler),
        name,
        background,
    })));
}

/// Changes a node of the open screen named `name`.
pub fn set_on(name: &str, id: &str, change: Change) -> bool {
    let mut c = CLIENT.lock().unwrap();
    c.stack
        .iter_mut()
        .filter(|o| o.name.as_deref() == Some(name))
        .any(|o| o.view.change(id, &change))
}

/// Whether the screen named `name` is open.
pub fn is_open(name: &str) -> bool {
    CLIENT
        .lock()
        .unwrap()
        .stack
        .iter()
        .any(|o| o.name.as_deref() == Some(name))
}

/// Closes the screen named `name`, if it is open; the others stay.
pub fn close_named(name: &str) {
    defer(Deferred::CloseNamed(name.into()));
}

/// Closes the top screen; the one under it shows again.
pub fn back() {
    defer(Deferred::Back);
}

/// Closes every `craftorio_ui` screen.
pub fn close() {
    defer(Deferred::Close);
}

/// Sends a chat line or a command (`/giveup`) to the server, as the player.
pub fn send_chat(line: &str) {
    defer(Deferred::Chat(line.into()));
}

pub(crate) fn narrate(line: String) {
    defer(Deferred::Narrate(line));
}

/// Changes a node of the top screen.
pub fn set(id: &str, change: Change) -> bool {
    CLIENT
        .lock()
        .unwrap()
        .stack
        .last_mut()
        .is_some_and(|o| o.view.change(id, &change))
}

/// Puts widgets on a game screen whenever it is open (the pause menu, a container of a menu type), until `detach`.
/// `key` names the attachment; a second `attach` with the same key replaces it.
pub fn attach(key: &str, target: Target, place: Place, root: Node, handler: Option<Handler>) {
    let mut c = CLIENT.lock().unwrap();
    c.attached.retain(|a| a.key != key);
    let view = View::new(root);
    c.attached.push(Attached {
        key: key.into(),
        target,
        place,
        room: 0.0,
        view,
        source: Source::Local(handler),
        made: 0,
        seen: true,
        stay: true,
    });
}

pub fn detach(key: &str) {
    CLIENT.lock().unwrap().attached.retain(|a| a.key != key);
}

/// Changes a node of an attachment.
pub fn set_attached(key: &str, id: &str, change: Change) -> bool {
    CLIENT
        .lock()
        .unwrap()
        .attached
        .iter_mut()
        .find(|a| a.key == key)
        .is_some_and(|a| a.view.change(id, &change))
}

/// Shows a HUD element of this client's own (no server).
#[cfg(feature = "hud")]
pub fn hud(host: &dyn ClientHost, owner: &str, id: &str, hud: Hud) {
    CLIENT.lock().unwrap().huds.show(owner, id, hud, host.millis());
}

#[cfg(feature = "hud")]
pub fn hud_remove(owner: &str, id: &str) {
    CLIENT.lock().unwrap().huds.remove(owner, id);
}

/// Sends a message to the server.
pub(crate) fn send(host: &dyn ClientHost, message: &ToServer) {
    let (Some(packet), Some(c2s)) = (wire::pack(message), wire::c2s()) else {
        return;
    };
    match mod_api::encode_payload(&packet, wire::MAX_BYTES + 64) {
        Ok(bytes) => {
            if let Err(e) = host.queue_payload_to_server(&c2s, PayloadBytes(bytes)) {
                eprintln!("craftorio_ui: a message to the server was not sent: {e:?}");
            }
        }
        Err(e) => eprintln!("craftorio_ui: a message to the server was not encoded: {e:?}"),
    }
}

/// Gives the events of a view to its handler or to the server. Called without the lock.
pub(crate) fn deliver(host: &dyn ClientHost, source: &Source, events: Vec<Event>) {
    for event in events {
        match source {
            Source::Local(Some(handler)) => handler(host, &event),
            Source::Local(None) => {}
            Source::Server(token) => send(host, &ToServer::Action { token: *token, event }),
        }
    }
}

/// Each client tick: the deferred work, a closed mod screen, the attachments' and the HUD's times.
pub(crate) fn tick(host: &mut dyn ClientHost) {
    // every `craftorio_ui` screen is one mod screen of the mod that has CUI
    let Some(mod_id) = crate::ids::mod_id() else { return };
    let work: Vec<Deferred> = std::mem::take(&mut *QUEUE.lock().unwrap());
    for d in work {
        match d {
            Deferred::Open(opened) => {
                let opened = *opened;
                if opened.name.as_deref().is_some_and(is_open) {
                    continue;
                }
                if host.mod_screen() != Some(mod_id) && !open_mod_screen(host, mod_id) {
                    eprintln!("craftorio_ui: the screen cannot open now (another screen is open)");
                    if let Source::Server(token) = opened.source {
                        send(&*host, &ToServer::Closed { token });
                    }
                    continue;
                }
                CLIENT.lock().unwrap().stack.push(opened);
            }
            Deferred::Back => {
                let closed = CLIENT.lock().unwrap().stack.pop();
                if let Some(Opened {
                    source: Source::Server(token),
                    ..
                }) = closed
                {
                    send(&*host, &ToServer::Closed { token });
                }
                if CLIENT.lock().unwrap().stack.is_empty() {
                    host.mod_screen_close(mod_id);
                }
            }
            Deferred::Close => host.mod_screen_close(mod_id),
            Deferred::CloseNamed(name) => {
                let empty = {
                    let mut c = CLIENT.lock().unwrap();
                    let before = c.stack.len();
                    c.stack.retain(|o| o.name.as_deref() != Some(name.as_str()));
                    before != c.stack.len() && c.stack.is_empty()
                };
                if empty {
                    host.mod_screen_close(mod_id);
                }
            }
            Deferred::Chat(line) => {
                if let Err(e) = host.send_chat(&line) {
                    eprintln!("craftorio_ui: the chat line was not sent: {e}");
                }
            }
            Deferred::Narrate(line) => {
                let _ = host.narrate(&Text::literal(line), Narration::Now);
            }
        }
    }
    let now = host.millis();
    let screen = host.current_screen();
    let mut closed = Vec::new();
    {
        let mut c = CLIENT.lock().unwrap();
        if host.mod_screen() != Some(mod_id) {
            for o in c.stack.drain(..) {
                if let Source::Server(token) = o.source {
                    closed.push(token);
                }
            }
        }
        let shown = |t: &Target| screen.as_ref().is_some_and(|s| t.matches(&s.id, s.menu.as_deref()));
        c.attached.retain_mut(|a| {
            if a.stay || !matches!(a.source, Source::Server(_)) {
                return true;
            }
            if shown(&a.target) {
                a.seen = true;
                return true;
            }
            !a.seen && now.saturating_sub(a.made) < ATTACH_WAIT_MS
        });
        #[cfg(feature = "hud")]
        c.huds.expire(now);
    }
    for token in closed {
        send(&*host, &ToServer::Closed { token });
    }
}

/// Opens our mod screen. A game screen that is open (the pause menu, a container) closes first, as its Escape
/// closes it: the player asked for the new screen on it.
fn open_mod_screen(host: &mut dyn ClientHost, mod_id: &str) -> bool {
    if host.mod_screen_open(mod_id) {
        return true;
    }
    host.close_screen() && host.mod_screen_open(mod_id)
}

/// The player left the world: nothing of this one stays.
pub(crate) fn reset() {
    let mut c = CLIENT.lock().unwrap();
    c.stack.clear();
    c.attached.retain(|a| matches!(a.source, Source::Local(_)));
    #[cfg(feature = "hud")]
    c.huds.clear();
}
