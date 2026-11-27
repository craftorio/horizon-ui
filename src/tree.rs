//! A screen as data: a tree of nodes. The same form is built in Rust, read from JSON, sent on the wire and given to
//! the command. No game here.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The version of the tree's JSON form. A tree of another version is refused.
pub const VERSION: u32 = 1;
/// At most this many nodes in a tree.
pub const MAX_NODES: usize = 4096;
/// At most this deep.
pub const MAX_DEPTH: usize = 32;
/// The longest text a text field takes.
pub const MAX_TEXT: usize = 256;

/// Text that a player sees: a translation key with its arguments, or plain text (for names and numbers).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Label {
    /// `{"key": "knockout.body.title", "args": ["Steve"]}`
    Key {
        key: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<Label>,
    },
    /// `{"text": "Steve"}`
    Text { text: String },
}

impl Label {
    pub fn key(key: &str) -> Self {
        Label::Key {
            key: key.into(),
            args: Vec::new(),
        }
    }
    pub fn key_with(key: &str, args: Vec<Label>) -> Self {
        Label::Key { key: key.into(), args }
    }
    pub fn text(text: &str) -> Self {
        Label::Text { text: text.into() }
    }
}

/// A width or a height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// What the content needs.
    #[default]
    Content,
    /// GUI pixels.
    Fixed(f32),
    /// A share of the space that is left, by weight.
    Fill(f32),
}

/// Where children sit across the main axis, and where a widget sits in a bigger box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Start,
    Center,
    End,
}

/// How a button looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Vanilla's button.
    #[default]
    Normal,
    /// Vanilla's button, red: an action that cannot be undone ("Give up").
    Danger,
}

/// The colour of a progress bar: vanilla's boss bar colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarColor {
    Pink,
    Blue,
    Red,
    #[default]
    Green,
    Yellow,
    Purple,
    White,
}

impl BarColor {
    pub fn name(self) -> &'static str {
        match self {
            BarColor::Pink => "pink",
            BarColor::Blue => "blue",
            BarColor::Red => "red",
            BarColor::Green => "green",
            BarColor::Yellow => "yellow",
            BarColor::Purple => "purple",
            BarColor::White => "white",
        }
    }
}

/// The children of a row, a column, a grid or a stack, and how they are spread.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Group {
    #[serde(default)]
    pub children: Vec<Node>,
    #[serde(default)]
    pub gap: f32,
    #[serde(default)]
    pub padding: f32,
    #[serde(default)]
    pub align: Align,
}

/// What a node is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Row(Group),
    Column(Group),
    Grid {
        columns: usize,
        #[serde(flatten)]
        group: Group,
    },
    Stack(Group),
    /// One child that scrolls up and down, clipped, with a scroll bar.
    Scroll {
        child: Box<Node>,
    },
    /// One child on vanilla's panel (the background of a container window).
    Panel {
        child: Box<Node>,
        #[serde(default)]
        padding: f32,
    },
    Spacer,
    Label {
        text: Label,
        #[serde(default = "white")]
        color: u32,
        #[serde(default)]
        shadow: bool,
    },
    Button {
        label: Label,
        #[serde(default)]
        style: Style,
    },
    Checkbox {
        label: Label,
        #[serde(default)]
        checked: bool,
    },
    Slider {
        label: Label,
        min: f64,
        max: f64,
        #[serde(default)]
        step: f64,
        value: f64,
    },
    /// A button that goes through its options on each press: "Mode: Fast".
    Cycle {
        label: Label,
        options: Vec<Label>,
        index: usize,
    },
    TextField {
        #[serde(default)]
        value: String,
        #[serde(default = "max_text")]
        max_length: usize,
        #[serde(default)]
        hint: Option<Label>,
    },
    /// An item's icon (`minecraft:stone`), or a GUI sprite (`gui/sprites/...`), 16 pixels.
    Icon {
        #[serde(default)]
        item: Option<String>,
        #[serde(default)]
        sprite: Option<String>,
    },
    Progress {
        value: f32,
        #[serde(default)]
        label: Option<Label>,
        #[serde(default)]
        color: BarColor,
    },
}

fn white() -> u32 {
    0xFFFF_FFFF
}

fn max_text() -> usize {
    MAX_TEXT
}

fn yes() -> bool {
    true
}

fn is_true(b: &bool) -> bool {
    *b
}

/// One node of a tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    /// The id of a widget, unique in its tree: a press or a change names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(flatten)]
    pub kind: Kind,
    #[serde(default)]
    pub width: Size,
    #[serde(default)]
    pub height: Size,
    /// An inactive widget is grey, takes no input and Tab skips it.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub active: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tooltip: Vec<Label>,
    /// The command the server runs when the player uses this widget (screens of WebAssembly mods, see
    /// `crate::command`). `{player}`, `{token}` and `{value}` are put in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

impl Node {
    pub fn new(kind: Kind) -> Self {
        Node {
            id: None,
            kind,
            width: Size::Content,
            height: Size::Content,
            active: true,
            tooltip: Vec::new(),
            command: None,
        }
    }
    pub fn id(mut self, id: &str) -> Self {
        self.id = Some(id.into());
        self
    }
    pub fn width(mut self, size: Size) -> Self {
        self.width = size;
        self
    }
    pub fn height(mut self, size: Size) -> Self {
        self.height = size;
        self
    }
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
    pub fn tooltip(mut self, lines: Vec<Label>) -> Self {
        self.tooltip = lines;
        self
    }
    /// The children, in order (none for a widget).
    pub fn children(&self) -> Vec<&Node> {
        match &self.kind {
            Kind::Row(g) | Kind::Column(g) | Kind::Stack(g) | Kind::Grid { group: g, .. } => {
                g.children.iter().collect()
            }
            Kind::Scroll { child } | Kind::Panel { child, .. } => vec![child],
            _ => Vec::new(),
        }
    }
    /// Whether the player can use it: it takes the focus and sends events.
    pub fn interactive(&self) -> bool {
        matches!(
            self.kind,
            Kind::Button { .. }
                | Kind::Checkbox { .. }
                | Kind::Slider { .. }
                | Kind::Cycle { .. }
                | Kind::TextField { .. }
        )
    }
    /// Every node, in order (the node first, then its children): the index of a node in this list is its place in
    /// the layout and in the state.
    pub fn flatten(&self) -> Vec<&Node> {
        let mut out = Vec::new();
        fn walk<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
            out.push(node);
            for child in node.children() {
                walk(child, out);
            }
        }
        walk(self, &mut out);
        out
    }
    /// The node with this id.
    pub fn find(&self, id: &str) -> Option<&Node> {
        self.flatten().into_iter().find(|n| n.id.as_deref() == Some(id))
    }
    pub fn find_mut(&mut self, id: &str) -> Option<&mut Node> {
        if self.id.as_deref() == Some(id) {
            return Some(self);
        }
        match &mut self.kind {
            Kind::Row(g) | Kind::Column(g) | Kind::Stack(g) | Kind::Grid { group: g, .. } => {
                g.children.iter_mut().find_map(|c| c.find_mut(id))
            }
            Kind::Scroll { child } | Kind::Panel { child, .. } => child.find_mut(id),
            _ => None,
        }
    }
}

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
