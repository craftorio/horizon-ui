//! The JSON form of a tree and its checks. No game here.

use crate::tree::{Kind, MAX_DEPTH, MAX_NODES, MAX_TEXT, Node, VERSION};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Why a tree is refused.
#[derive(Clone, Debug, PartialEq)]
pub enum TreeError {
    TooBig(usize),
    TooDeep,
    MissingId(usize),
    DuplicateId(String),
    Invalid { id: String, reason: &'static str },
    Json(String),
    Version(u32),
}

/// A tree as JSON: `{"version": 1, "root": {...}}`.
#[derive(Serialize, Deserialize)]
struct Document {
    version: u32,
    root: Node,
}

pub fn to_json(root: &Node) -> String {
    serde_json::to_string(&Document {
        version: VERSION,
        root: root.clone(),
    })
    .unwrap_or_default()
}

pub fn from_json(json: &str) -> Result<Node, TreeError> {
    let doc: Document = serde_json::from_str(json).map_err(|e| TreeError::Json(e.to_string()))?;
    if doc.version != VERSION {
        return Err(TreeError::Version(doc.version));
    }
    check(&doc.root)?;
    Ok(doc.root)
}

/// Checks a tree: its size and depth, an id on each widget the player uses, ids unique, values in range.
pub fn check(root: &Node) -> Result<(), TreeError> {
    fn depth(node: &Node, d: usize) -> bool {
        d <= MAX_DEPTH && node.children().into_iter().all(|c| depth(c, d + 1))
    }
    if !depth(root, 0) {
        return Err(TreeError::TooDeep);
    }
    let nodes = root.flatten();
    if nodes.len() > MAX_NODES {
        return Err(TreeError::TooBig(nodes.len()));
    }
    let mut seen = HashSet::new();
    for (index, node) in nodes.iter().enumerate() {
        match &node.id {
            Some(id) if !seen.insert(id.clone()) => return Err(TreeError::DuplicateId(id.clone())),
            None if node.interactive() => return Err(TreeError::MissingId(index)),
            _ => {}
        }
        let id = node.id.clone().unwrap_or_default();
        let bad = |reason| Err(TreeError::Invalid { id: id.clone(), reason });
        match &node.kind {
            Kind::Slider {
                min, max, value, step, ..
            } => {
                if min.partial_cmp(max) != Some(std::cmp::Ordering::Less)
                    || !(min..=max).contains(&value)
                    || *step < 0.0
                {
                    return bad("slider range");
                }
            }
            Kind::Cycle { options, index, .. } if *index >= options.len() => return bad("cycle index"),
            Kind::TextField { value, max_length, .. }
                if *max_length == 0 || *max_length > MAX_TEXT || value.chars().count() > *max_length =>
            {
                return bad("text length");
            }
            Kind::Grid { columns: 0, .. } => return bad("grid columns"),
            _ => {}
        }
    }
    Ok(())
}
