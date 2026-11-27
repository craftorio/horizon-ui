//! Text fields: Horizon's own (`mod_api::client::widgets`, vanilla's `EditBox`), with its caret, selection,
//! clipboard, narration and controller focus. `State` gives them the focus; this module gives them the keys.

use crate::event::{Action, Event, Value};
use crate::state::{State, Tag};
use crate::text::resolve;
use crate::tree::Kind;
use mod_api::client::widgets::{Outcome, TextField, WidgetId, Widgets};
use mod_api::{ClientHost, DrawContext};

#[derive(Default)]
pub struct Fields {
    group: Widgets,
    /// Each field: the node's index, and the field in the group.
    ids: Vec<(usize, WidgetId)>,
    /// Each field's hint, shown while it is empty.
    hints: Vec<Option<String>>,
}

impl Fields {
    /// Makes the fields of a tree that was just laid out, or moves them to the new layout.
    pub fn sync(&mut self, host: &dyn ClientHost, state: &State) {
        let nodes = state.nodes();
        let fields: Vec<usize> = (0..nodes.len()).filter(|i| state.tag(*i) == Tag::Field).collect();
        if fields.len() != self.ids.len() || fields.iter().zip(&self.ids).any(|(a, (b, _))| a != b) {
            *self = Fields::default();
            for i in &fields {
                if let Kind::TextField {
                    value,
                    max_length,
                    hint,
                } = &nodes[*i].kind
                {
                    let mut field = TextField::new([0.0; 4], *max_length);
                    field.set_value(value);
                    let hint = hint.as_ref().map(|h| resolve(&host, h));
                    field.suggestion = hint.clone().filter(|_| value.is_empty());
                    let id = self.group.add_text_field(field);
                    self.ids.push((*i, id));
                    self.hints.push(hint);
                }
            }
        }
        for (i, id) in &self.ids {
            let rect = state.rect(*i).unwrap_or_default();
            let active = nodes[*i].active;
            if let Some(field) = self.group.text_field_mut(*id) {
                field.rect = rect;
                field.active = active;
            }
        }
        self.focus(host, state);
    }

    /// Gives the group's focus to the focused field, or to none.
    pub fn focus(&mut self, host: &dyn ClientHost, state: &State) {
        let want = state
            .focus
            .and_then(|f| self.ids.iter().find(|(i, _)| *i == f).map(|(_, id)| *id));
        if self.group.focused() != want {
            self.group.set_focus(host, want);
        }
    }

    pub fn draw(&mut self, draw: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        let _ = self.group.draw(draw, host, mouse);
    }

    pub fn press(&mut self, host: &dyn ClientHost, at: [f32; 2], button: i32, modifiers: u32) -> bool {
        self.group.mouse_pressed(host, at, button, modifiers).handled()
    }

    pub fn release(&mut self, button: i32) {
        self.group.mouse_released(button);
    }

    pub fn dragged(&mut self, host: &dyn ClientHost, at: [f32; 2], button: i32) {
        self.group.mouse_dragged(host, at, button);
    }

    /// A key for the focused field. The events of a changed text and of Enter.
    pub fn key(&mut self, host: &dyn ClientHost, state: &mut State, key: &str, modifiers: u32) -> (bool, Vec<Event>) {
        if self.group.focused().is_none() {
            return (false, Vec::new());
        }
        let outcome = self.group.key_pressed(host, key, modifiers);
        (outcome.handled(), self.events(state, outcome))
    }

    pub fn char_typed(&mut self, host: &dyn ClientHost, state: &mut State, c: char) -> (bool, Vec<Event>) {
        if self.group.focused().is_none() {
            return (false, Vec::new());
        }
        let outcome = self.group.char_typed(host, c);
        (outcome.handled(), self.events(state, outcome))
    }

    /// The events of an outcome; the tree takes the field's new text.
    fn events(&mut self, state: &mut State, outcome: Outcome) -> Vec<Event> {
        let action = match outcome {
            Outcome::Changed(_) => Action::Changed,
            Outcome::Submitted(_) => Action::Submitted,
            _ => return Vec::new(),
        };
        let Some((i, id)) = self
            .group
            .focused()
            .and_then(|f| self.ids.iter().find(|(_, id)| *id == f).copied())
        else {
            return Vec::new();
        };
        let text = self
            .group
            .text_field(id)
            .map(|f| f.value().to_owned())
            .unwrap_or_default();
        self.hint(id, text.is_empty());
        let node_id = state.nodes()[i].id.clone().unwrap_or_default();
        if let Some(node) = state.root.find_mut(&node_id)
            && let Kind::TextField { value, .. } = &mut node.kind
        {
            value.clone_from(&text);
        }
        vec![Event {
            node: node_id,
            action,
            value: Some(Value::Text(text)),
        }]
    }

    /// The hint of field `id` shows only while it is empty, as vanilla's `EditBox.setHint`.
    fn hint(&mut self, id: WidgetId, empty: bool) {
        let hint = self
            .ids
            .iter()
            .position(|(_, f)| *f == id)
            .and_then(|n| self.hints[n].clone());
        if let Some(field) = self.group.text_field_mut(id) {
            field.suggestion = hint.filter(|_| empty);
        }
    }

    /// A mod set a field's text: the field shows it.
    pub fn set_text(&mut self, state: &State) {
        let nodes = state.nodes();
        for (i, id) in &self.ids {
            if let (Kind::TextField { value, .. }, Some(field)) = (&nodes[*i].kind, self.group.text_field_mut(*id))
                && field.value() != value
            {
                field.set_value(value);
            }
        }
    }
}
