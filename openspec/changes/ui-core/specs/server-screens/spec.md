## ADDED Requirements

### Requirement: A server mod opens a screen on a player's client

A native server mod SHALL open a screen on a player's client through `craftorio_ui`'s server API, with a tree and a
handler. The server SHALL give the screen a token. The player's presses, changes and submits SHALL come back to that
handler on the server, with the player, the widget's id and the value. The mod SHALL change one value of an open
screen by its widget id without sending the tree again, and SHALL close the screen.

#### Scenario: A press reaches the server

- **WHEN** a player presses a button of a screen that a server mod opened
- **THEN** the mod's handler on the server gets the player, the token and the button's id

#### Scenario: A value changes on the server

- **WHEN** the mod sets the label `status` of an open screen
- **THEN** the player sees the new label, and the other widgets keep their state

### Requirement: The server has the authority

The client SHALL only send what the player did. The server SHALL drop an action for a token that the player does not
have, for a widget that is not in the tree, or for an inactive widget. It SHALL check each value against the tree:
a slider value in its range, a cycle value in its list, a text no longer than its maximum. A player who leaves SHALL
lose their tokens. For a screen attached to a menu, the server SHALL check that the player still has that menu open.

#### Scenario: A forged action

- **WHEN** a client sends an action for a token of another player
- **THEN** the server drops it and no handler runs

#### Scenario: A value out of range

- **WHEN** a client sends the value 99 for a slider from 0 to 10
- **THEN** the server drops the action

### Requirement: The channels are optional

The payload channels `craftorio_ui:s2c` and `craftorio_ui:c2s` SHALL be optional, so a client without `craftorio_ui`
can join. The server API SHALL tell the mod when a player's client has no `craftorio_ui`, so the mod can use its
fallback.

#### Scenario: A player without the mod

- **WHEN** a server mod opens a screen for a player whose client has no `craftorio_ui`
- **THEN** the call returns an error that says the client has no `craftorio_ui`, and nothing is sent

### Requirement: WebAssembly server mods use a command

`craftorio_ui` SHALL have the command `/craftorio_ui` with `open`, `set`, `close` and `hud`, which take the tree or the
element as JSON. Only the console and operators SHALL run it. A widget in the JSON MAY name a command. When the player
uses that widget, the server SHALL run the command as the console, with `{player}`, `{token}` and `{value}` put in. A
value SHALL be checked and quoted before it goes into the command, so it cannot add words to it.

#### Scenario: A WebAssembly mod gets a click

- **WHEN** Grief Protection opens a screen with `/craftorio_ui open` and the player presses a button whose command is
  `griefprotection ui trust {player} {value}`
- **THEN** the server runs that command for that player, and Grief Protection's command gets the click

#### Scenario: A player tries to run the command

- **WHEN** a player who is not an operator types `/craftorio_ui open`
- **THEN** the command is refused
