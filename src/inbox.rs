//! The messages of the server on the client: screens, attachments, changes, HUD elements.

use crate::client::{Attached, Background, CLIENT, Deferred, Opened, Source, defer};
use crate::view::View;
use crate::wire::ToClient;
use mod_api::ClientHost;

/// A message from the server.
pub(crate) fn received(host: &dyn ClientHost, message: ToClient) {
    let mut c = CLIENT.lock().unwrap();
    match message {
        ToClient::Open { token, title, root, .. } => {
            drop(c);
            let (name, background) = (None, Background::Shade);
            let view = View::new(root);
            defer(Deferred::Open(Box::new(Opened {
                view,
                title,
                source: Source::Server(token),
                name,
                background,
            })));
        }
        ToClient::Attach {
            token,
            target,
            place,
            room,
            stay,
            root,
            ..
        } => {
            let key = format!("server:{token}");
            // a new attachment of the server on the same screen takes the place of an old one
            c.attached
                .retain(|a| a.key != key && !(matches!(a.source, Source::Server(_)) && a.target == target));
            let view = View::new(root);
            let source = Source::Server(token);
            c.attached.push(Attached {
                key,
                target,
                place,
                room,
                view,
                source,
                made: host.millis(),
                seen: false,
                stay,
            });
        }
        ToClient::Set { token, node, change } => {
            let key = format!("server:{token}");
            if let Some(a) = c.attached.iter_mut().find(|a| a.key == key) {
                a.view.change(&node, &change);
            }
            for o in c
                .stack
                .iter_mut()
                .filter(|o| matches!(o.source, Source::Server(t) if t == token))
            {
                o.view.change(&node, &change);
            }
        }
        ToClient::Close { token } => {
            let key = format!("server:{token}");
            c.attached.retain(|a| a.key != key);
            let before = c.stack.len();
            c.stack.retain(|o| !matches!(o.source, Source::Server(t) if t == token));
            if before != c.stack.len() && c.stack.is_empty() {
                drop(c);
                defer(Deferred::Close);
            }
        }
        #[cfg(feature = "hud")]
        ToClient::Hud { owner, id, hud } => c.huds.show(&owner, &id, hud, host.millis()),
        #[cfg(feature = "hud")]
        ToClient::HudRemove { owner, id } => c.huds.remove(&owner, &id),
    }
}
