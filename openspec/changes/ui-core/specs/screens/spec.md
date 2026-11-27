## ADDED Requirements

### Requirement: A mod opens a screen of its own on the client

A native mod SHALL open a screen on the client with `craftorio_ui`'s API. The screen SHALL open over the world with
the vanilla menu background, free the mouse, and get all the screen input. A handled input SHALL go no further. The
mod SHALL get an event for each press, change and submit, with the widget's id.

#### Scenario: A button press

- **WHEN** the player clicks a button with the id `done`
- **THEN** the mod's handler gets `Pressed("done")`, and the game plays the vanilla click sound

#### Scenario: Another screen is open

- **WHEN** a mod opens a screen while the player has a book open
- **THEN** the screen does not open, and the mod gets an error that says why

### Requirement: The screen stack

A screen SHALL open over the `craftorio_ui` screen that is open. Escape and the Back button SHALL close the top screen
and show the one before. Escape on the last screen SHALL close the mod screen. Only `craftorio_ui` SHALL call
`mod_screen_open` for the screens of the mods that use it.

#### Scenario: Back

- **WHEN** a settings screen opens a second screen and the player presses Escape
- **THEN** the second screen closes and the settings screen shows again, with its values

### Requirement: Widgets on a container screen

A server mod SHALL put widgets on a container screen that it opened for a player. The widgets SHALL show under the
container window, or in a panel on its right. A press on an attached widget SHALL NOT reach the slot under it. The
widgets SHALL go when the container screen closes.

#### Scenario: Take all on a body

- **WHEN** Knockout opens the body menu for a player with `craftorio_ui` on the client
- **THEN** a vanilla "Take all" button shows under the chest window, and its press gives the player all the items that
  fit

#### Scenario: The menu opens after the attach

- **WHEN** the attach message comes before the container screen opens on the client
- **THEN** the client keeps it for 2 seconds and puts the widgets on the container screen that opens and matches

#### Scenario: A client without the mod

- **WHEN** a player without `craftorio_ui` opens the body menu
- **THEN** the menu works as before, with the hopper "Take all" slot

### Requirement: A container screen of a mod's menu type looks like vanilla's

`craftorio_ui` SHALL give a mod the slot positions of a container screen of its own menu type and SHALL draw its
panel and slot frames as vanilla's container screens look, under the items. The texts and buttons of such a screen
SHALL be an attachment in its panel.

#### Scenario: A body screen

- **WHEN** a server mod opens its menu type with four armour slots and a grid of items for a player
- **THEN** the player sees one vanilla panel with the armour slots apart, the items, the mod's texts and buttons, and
  the player's inventory below, and a click on a slot goes to the server as on any container
