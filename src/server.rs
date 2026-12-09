//! The server side: a server mod opens a screen, puts widgets on a container screen, changes a value, or shows a
//! HUD element on a player's client, and gets the player's events back. The server has the authority: it checks
//! each event against the tree it sent, and keeps the values it took.

use crate::event::{Action, Change, Event, apply, valid};
use crate::hud::Hud;
use crate::tree::{Label, Node, TreeError, check};
use crate::view::Place;
use crate::wire::{self, Packet, Target, ToClient, ToServer};
use mod_api::{IPayloadContext, PayloadSendError, ServerHost};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

/// What a server mod does with a player's event. It runs on the server thread, without `craftorio_ui`'s lock.
pub type Handler = Arc<dyn Fn(&mut dyn ServerHost, u128, &Event) + Send + Sync>;

/// Why a call did nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum UiError {
    /// The player's client has no `craftorio_ui`: use the mod's fallback (a chest menu, a chat line).
    NoClient,
    NoPlayer,
    Tree(TreeError),
    TooBig,
    NoScreen,
    Send(String),
    /// The mod that has this copy of CUI did not turn on its HUD layer (`Ids::with_hud`).
    NoHud,
}

struct Session {
    player: u128,
    owner: String,
    root: Node,
    handler: Option<Handler>,
    /// The menu the widgets are on: they go when it closes.
    window: Option<i32>,
}

#[derive(Default)]
struct Server {
    next: u32,
    sessions: HashMap<u32, Session>,
}

static SERVER: LazyLock<Mutex<Server>> = LazyLock::new(Default::default);
pub(crate) static TO_CLIENT: OnceLock<mod_api::ToClient<Packet>> = OnceLock::new();

fn send(host: &mut dyn ServerHost, player: u128, message: &ToClient) -> Result<(), UiError> {
    let packet = wire::pack(message).ok_or(UiError::TooBig)?;
    let handle = host.player(player).ok_or(UiError::NoPlayer)?;
    let token = TO_CLIENT.get().ok_or(UiError::NoClient)?;
    match token.send(host, handle, &packet) {
        Ok(_) => Ok(()),
        Err(PayloadSendError::UnsupportedPeer(_)) => Err(UiError::NoClient),
        Err(e) => Err(UiError::Send(format!("{e:?}"))),
    }
}

fn start(
    player: u128,
    owner: &str,
    root: &Node,
    handler: Option<Handler>,
    window: Option<i32>,
) -> Result<u32, UiError> {
    check(root).map_err(UiError::Tree)?;
    let mut s = SERVER.lock().unwrap();
    s.next = s.next.wrapping_add(1).max(1);
    let token = s.next;
    s.sessions.insert(
        token,
        Session {
            player,
            owner: owner.into(),
            root: root.clone(),
            handler,
            window,
        },
    );
    Ok(token)
}

fn forget(token: u32) {
    SERVER.lock().unwrap().sessions.remove(&token);
}

/// Opens a screen of `owner` (a mod id) on `player`'s client. The player's events go to `handler`. Its token, for
/// `set` and `close`.
pub fn open(
    host: &mut dyn ServerHost,
    player: u128,
    owner: &str,
    title: Option<Label>,
    root: Node,
    handler: Option<Handler>,
) -> Result<u32, UiError> {
    let token = start(player, owner, &root, handler, None)?;
    let message = ToClient::Open {
        token,
        owner: owner.into(),
        title,
        root,
    };
    send(host, player, &message).inspect_err(|_| forget(token))?;
    Ok(token)
}

/// Puts widgets on a game screen of `player`: the container screen of menu `window` that the mod has just opened
/// (`target` names its menu type; the widgets go when the menu closes), or, with no window, a screen such as the
/// pause menu (`Target::screen("paused")`; the widgets stay until `close`). `room`: the GUI pixels they take right
/// of a container window.
#[allow(clippy::too_many_arguments)]
pub fn attach(
    host: &mut dyn ServerHost,
    player: u128,
    owner: &str,
    window: Option<i32>,
    target: Target,
    place: Place,
    room: f32,
    root: Node,
    handler: Option<Handler>,
) -> Result<u32, UiError> {
    let token = start(player, owner, &root, handler, window)?;
    let message = ToClient::Attach {
        token,
        owner: owner.into(),
        target,
        place,
        room,
        stay: window.is_none(),
        root,
    };
    send(host, player, &message).inspect_err(|_| forget(token))?;
    Ok(token)
}

/// Changes one node of an open screen or attachment. The server's copy changes too, so its checks follow.
pub fn set(host: &mut dyn ServerHost, player: u128, token: u32, node: &str, change: Change) -> Result<(), UiError> {
    {
        let mut s = SERVER.lock().unwrap();
        let session = s
            .sessions
            .get_mut(&token)
            .filter(|s| s.player == player)
            .ok_or(UiError::NoScreen)?;
        apply(&mut session.root, node, &change);
    }
    send(
        host,
        player,
        &ToClient::Set {
            token,
            node: node.into(),
            change,
        },
    )
}

/// Closes a screen or an attachment.
pub fn close(host: &mut dyn ServerHost, player: u128, token: u32) -> Result<(), UiError> {
    let had = SERVER
        .lock()
        .unwrap()
        .sessions
        .remove(&token)
        .is_some_and(|s| s.player == player);
    if !had {
        return Err(UiError::NoScreen);
    }
    send(host, player, &ToClient::Close { token })
}

/// Whether `token` is still open for `player`.
pub fn is_open(player: u128, token: u32) -> bool {
    SERVER
        .lock()
        .unwrap()
        .sessions
        .get(&token)
        .is_some_and(|s| s.player == player)
}

/// Shows a HUD element on `player`'s client, in place of `owner`'s element `id`.
pub fn hud(host: &mut dyn ServerHost, player: u128, owner: &str, id: &str, hud: Hud) -> Result<(), UiError> {
    hud_on()?;
    check(&hud.root).map_err(UiError::Tree)?;
    send(
        host,
        player,
        &ToClient::Hud {
            owner: owner.into(),
            id: id.into(),
            hud,
        },
    )
}

pub fn hud_remove(host: &mut dyn ServerHost, player: u128, owner: &str, id: &str) -> Result<(), UiError> {
    hud_on()?;
    send(
        host,
        player,
        &ToClient::HudRemove {
            owner: owner.into(),
            id: id.into(),
        },
    )
}

/// Whether this copy has its HUD layer: a HUD element of a copy without it would never be drawn.
fn hud_on() -> Result<(), UiError> {
    match crate::ids::ids() {
        Some(ids) if ids.hud => Ok(()),
        _ => Err(UiError::NoHud),
    }
}

/// A message from a client.
pub(crate) fn received(packet: Packet, cx: &mut dyn IPayloadContext) -> Result<(), String> {
    let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
    let message: ToServer = match wire::unpack(&packet) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("craftorio_ui: a bad message from a client is dropped: {e}");
            return Ok(());
        }
    };
    match message {
        ToServer::Closed { token } => {
            let mut s = SERVER.lock().unwrap();
            if s.sessions
                .get(&token)
                .is_some_and(|s| s.player == player && s.window.is_none())
            {
                s.sessions.remove(&token);
            }
        }
        ToServer::Action { token, event } => {
            let Some((handler, command, owner)) = take_event(player, token, &event) else {
                eprintln!("craftorio_ui: an event that does not fit the screen is dropped: {event:?}");
                return Ok(());
            };
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            if let Some(handler) = handler {
                handler(host, player, &event);
            }
            if let Some(line) = command {
                let ran = host
                    .commands()
                    .run_command(&crate::widget_command::fill(&line, player, token, &event));
                if !ran {
                    eprintln!("craftorio_ui: the command of a widget of {owner} failed: {line}");
                }
            }
        }
    }
    Ok(())
}

/// Checks an event against the session's tree and keeps its value. The handler and the widget's command.
fn take_event(player: u128, token: u32, event: &Event) -> Option<(Option<Handler>, Option<String>, String)> {
    let mut s = SERVER.lock().unwrap();
    let Some(session) = s.sessions.get_mut(&token).filter(|s| s.player == player) else {
        eprintln!("craftorio_ui: no screen {token} of player {player:032x}");
        return None;
    };
    if !valid(&session.root, event) {
        eprintln!(
            "craftorio_ui: the screen {token} of {} has no such active widget",
            session.owner
        );
        return None;
    }
    if event.action == Action::Changed
        && let Some(value) = &event.value
    {
        apply(&mut session.root, &event.node, &Change::Value(value.clone()));
    }
    let command = session.root.find(&event.node).and_then(|n| n.command.clone());
    Some((session.handler.clone(), command, session.owner.clone()))
}

/// A menu closed: its attachments go.
pub(crate) fn menu_closed(host: &mut dyn ServerHost, player: u128, window: i32) {
    let closed: Vec<u32> = {
        let mut s = SERVER.lock().unwrap();
        let tokens = s
            .sessions
            .iter()
            .filter(|(_, s)| s.player == player && s.window == Some(window))
            .map(|(t, _)| *t)
            .collect();
        s.sessions
            .retain(|_, s| !(s.player == player && s.window == Some(window)));
        tokens
    };
    // the client forgets them too: a menu opened again at once must not find the old widgets
    for token in closed {
        let _ = send(host, player, &ToClient::Close { token });
    }
}

/// A player left: their screens go.
pub(crate) fn logged_out(player: u128) {
    SERVER.lock().unwrap().sessions.retain(|_, s| s.player != player);
}
