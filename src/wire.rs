//! The two payload channels of CUI, both optional (a client without the mod can join): `ids().s2c` from the server,
//! `ids().c2s` from the client (`craftorio_ui:s2c` and `craftorio_ui:c2s` in the native mod, `crate::ids`). A
//! message is JSON in one string, so the tree can grow without a new channel schema.

use crate::event::{Change, Event};
#[cfg(feature = "hud")]
use crate::hud::Hud;
use crate::tree::Node;
use crate::view::Place;
use mod_api::{PayloadCodec, PayloadDecodeError, PayloadId, PayloadReader, PayloadWriter};
use serde::{Deserialize, Serialize};

/// The longest message, in bytes of JSON (as a mod menu's extra data).
pub const MAX_BYTES: usize = 32 * 1024;

/// The body of both channels: JSON of at most `MAX_BYTES` (a plain `String` field allows only 4096 bytes).
#[derive(Debug, PartialEq)]
pub struct Packet {
    pub json: String,
}

impl PayloadCodec for Packet {
    fn encode(&self, out: &mut PayloadWriter) {
        out.str_within(&self.json, MAX_BYTES);
    }
    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        Ok(Packet {
            json: input.str_within(MAX_BYTES)?.to_owned(),
        })
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("craftorio_ui:packet/1")
    }
}

/// Which game screen an attachment goes on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Target {
    /// The screen's id (`ScreenView::id`: `inventory` for every container, `paused`...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    /// The menu type of a container screen (`minecraft:generic_9x6`, `knockout:body`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<String>,
}

impl Target {
    pub fn menu(menu: &str) -> Self {
        Target {
            screen: Some("inventory".into()),
            menu: Some(menu.into()),
        }
    }
    pub fn screen(screen: &str) -> Self {
        Target {
            screen: Some(screen.into()),
            menu: None,
        }
    }
    pub fn matches(&self, screen: &str, menu: Option<&str>) -> bool {
        self.screen.as_deref().is_none_or(|s| s == screen) && self.menu.as_deref().is_none_or(|m| Some(m) == menu)
    }
}

/// From the server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToClient {
    Open {
        token: u32,
        owner: String,
        #[serde(default)]
        title: Option<crate::tree::Label>,
        root: Node,
    },
    Attach {
        token: u32,
        owner: String,
        target: Target,
        place: Place,
        /// GUI pixels the attachment takes right of a container window (`screen_room`).
        #[serde(default)]
        room: f32,
        /// It stays until the server closes it (a pause menu button), not only while its menu is open.
        #[serde(default)]
        stay: bool,
        root: Node,
    },
    Set {
        token: u32,
        node: String,
        change: Change,
    },
    Close {
        token: u32,
    },
    #[cfg(feature = "hud")]
    Hud {
        owner: String,
        id: String,
        hud: Hud,
    },
    #[cfg(feature = "hud")]
    HudRemove {
        owner: String,
        id: String,
    },
}

/// From the client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToServer {
    Action { token: u32, event: Event },
    Closed { token: u32 },
}

/// The channel from the server, after `hooks::register`.
pub fn s2c() -> Option<PayloadId> {
    crate::ids::ids().map(|i| PayloadId(i.s2c.clone()))
}

/// The channel from the client, after `hooks::register`.
pub fn c2s() -> Option<PayloadId> {
    crate::ids::ids().map(|i| PayloadId(i.c2s.clone()))
}

/// A message as a packet; None when it is too big.
pub fn pack<T: Serialize>(message: &T) -> Option<Packet> {
    let json = serde_json::to_string(message).ok()?;
    (json.len() <= MAX_BYTES).then_some(Packet { json })
}

pub fn unpack<T: for<'de> Deserialize<'de>>(packet: &Packet) -> Result<T, String> {
    if packet.json.len() > MAX_BYTES {
        return Err("too big".into());
    }
    serde_json::from_str(&packet.json).map_err(|e| e.to_string())
}
