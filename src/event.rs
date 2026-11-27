//! What a player did with a widget, and the changes a mod makes to an open screen. No game here.

use crate::tree::{BarColor, Kind, Label, Node};
use serde::{Deserialize, Serialize};

/// The value of a widget.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Number(f64),
    Text(String),
}

impl Value {
    /// The value as a command argument: `true`, `2.5`, or the text.
    pub fn plain(&self) -> String {
        match self {
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => n.to_string(),
            Value::Text(t) => t.clone(),
        }
    }
}

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// A button was pressed.
    Pressed,
    /// A checkbox, slider, cycle button or text field has a new value.
    Changed,
    /// Enter in a text field.
    Submitted,
}

/// One thing a player did with a widget of a screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// The widget's id.
    pub node: String,
    pub action: Action,
    #[serde(default)]
    pub value: Option<Value>,
}

/// A change to one node of an open screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// The text of a label, or the label of a button, checkbox, slider or cycle button.
    Text(Label),
    /// The value of a checkbox, slider, cycle button, text field or progress bar.
    Value(Value),
    Active(bool),
    /// The colour of a progress bar.
    Color(BarColor),
}

/// Applies a change to the node `id` of `root`. False when there is no such node, or the change does not fit it.
pub fn apply(root: &mut Node, id: &str, change: &Change) -> bool {
    let Some(node) = root.find_mut(id) else {
        return false;
    };
    match (change, &mut node.kind) {
        (Change::Active(a), _) => node.active = *a,
        (Change::Color(c), Kind::Progress { color, .. }) => *color = *c,
        (Change::Text(t), Kind::Label { text, .. }) => *text = t.clone(),
        (
            Change::Text(t),
            Kind::Button { label, .. }
            | Kind::Checkbox { label, .. }
            | Kind::Slider { label, .. }
            | Kind::Cycle { label, .. },
        ) => *label = t.clone(),
        (Change::Text(t), Kind::Progress { label, .. }) => *label = Some(t.clone()),
        (Change::Value(Value::Bool(b)), Kind::Checkbox { checked, .. }) => *checked = *b,
        (Change::Value(Value::Number(n)), Kind::Slider { min, max, value, .. }) => *value = n.clamp(*min, *max),
        (Change::Value(Value::Number(n)), Kind::Cycle { options, index, .. }) => {
            if *n < 0.0 || *n as usize >= options.len() {
                return false;
            }
            *index = *n as usize;
        }
        (Change::Value(Value::Number(n)), Kind::Progress { value, .. }) => *value = (*n as f32).clamp(0.0, 1.0),
        (Change::Value(Value::Text(t)), Kind::TextField { value, max_length, .. }) => {
            *value = t.chars().take(*max_length).collect();
        }
        _ => return false,
    }
    true
}

/// Whether `event` fits the tree as the server sent it: the widget is there and active, the action fits the
/// widget, and the value is in range. The server calls it on each event from a client.
pub fn valid(root: &Node, event: &Event) -> bool {
    let Some(node) = root.find(&event.node) else {
        return false;
    };
    if !node.active {
        return false;
    }
    match (&node.kind, event.action, &event.value) {
        (Kind::Button { .. }, Action::Pressed, None) => true,
        (Kind::Checkbox { .. }, Action::Changed, Some(Value::Bool(_))) => true,
        (Kind::Slider { min, max, .. }, Action::Changed, Some(Value::Number(n))) => {
            n.is_finite() && (*min..=*max).contains(n)
        }
        (Kind::Cycle { options, .. }, Action::Changed, Some(Value::Number(n))) => {
            n.fract() == 0.0 && *n >= 0.0 && (*n as usize) < options.len()
        }
        (Kind::TextField { max_length, .. }, Action::Changed | Action::Submitted, Some(Value::Text(t))) => {
            t.chars().count() <= *max_length && !t.chars().any(char::is_control)
        }
        _ => false,
    }
}
