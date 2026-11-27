## ADDED Requirements

### Requirement: Widgets look like vanilla Minecraft

Each widget SHALL be drawn from the game's own widget sprites (`gui/sprites/widget/*`, and the boss bar sprites for a
progress bar) with their `gui.scaling` metadata, and its text SHALL be drawn with the game's font. The button and the
text field SHALL be drawn with Horizon's `widget_button` and `widget_text_field`. `craftorio_ui` SHALL NOT ship
widget textures of its own.

#### Scenario: A resource pack changes the button

- **WHEN** a resource pack replaces `widget/button`
- **THEN** the buttons of `craftorio_ui` show the pack's button, as the game's own buttons do

#### Scenario: An inactive button

- **WHEN** a mod makes a button inactive
- **THEN** it shows the `widget/button_disabled` sprite with grey text, and a click on it does nothing

### Requirement: The widget set

`craftorio_ui` SHALL give these widgets: button, text field, checkbox, slider, cycle button, label, icon (an item or
a sprite), scroll area with a scroll bar, tabs, panel, progress bar and tooltip. Each widget SHALL have an id that is
unique in its screen. A widget with a value (text field, checkbox, slider, cycle button) SHALL give its value to the
mod after each change.

#### Scenario: A slider is dragged

- **WHEN** the player drags a slider from 0 to the middle of a range from 0 to 10
- **THEN** the handle follows the mouse and the mod gets the value 5

#### Scenario: A tooltip

- **WHEN** the mouse stays over a widget that has a tooltip
- **THEN** a vanilla tooltip with its lines shows at the mouse

### Requirement: Focus, keyboard and narration

The widgets of a screen SHALL be in a focus order. Tab and Shift+Tab SHALL move the focus. Enter and Space SHALL press
the focused button. The arrow keys SHALL change the focused slider and cycle button. The mouse wheel SHALL scroll the
scroll area under the mouse. A widget that gets the focus or changes its value SHALL be spoken by the narrator when
the narrator is on.

#### Scenario: The keyboard only

- **WHEN** the player presses Tab twice and then Enter on a screen with three buttons
- **THEN** the second button is pressed

### Requirement: Layout

A screen SHALL be a tree of nodes. Containers SHALL be rows, columns, grids, stacks and scroll areas. Each node SHALL
have a width and a height that is fixed, from its content, or a share of the space that is left. Containers SHALL have
padding, a gap and an alignment. The layout SHALL run again when the GUI size changes. The default sizes SHALL be
vanilla's: a button 20 high, a gap of 4.

#### Scenario: The GUI scale changes

- **WHEN** the player changes the GUI scale while a screen is open
- **THEN** the screen is laid out again for the new size, and its widgets keep their values

#### Scenario: A list longer than the screen

- **WHEN** a column in a scroll area is higher than the scroll area
- **THEN** the scroll area shows a scroll bar, clips its children, and scrolls with the wheel and the bar

### Requirement: Screens as data

A tree SHALL be built in Rust code or read from JSON, and the two forms SHALL give the same screen. The JSON form SHALL
have a version. A tree that is not valid SHALL be refused with a message that names the node and the reason.

#### Scenario: A bad tree

- **WHEN** a mod gives a tree with two widgets that have the same id
- **THEN** `craftorio_ui` refuses it and logs the id and the owner mod

### Requirement: Player text is translated

Text in widgets SHALL be `Text` components. A mod SHALL give its text as translation keys of its own lang files.
`craftorio_ui`'s own text (Back, Close, Done) SHALL be in `assets/craftorio_ui/lang/` in en_us, ru_ru and uk_ua.

#### Scenario: A Ukrainian player

- **WHEN** a player whose game is in Ukrainian opens a screen
- **THEN** its labels and `craftorio_ui`'s own buttons are in Ukrainian
