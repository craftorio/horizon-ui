## ADDED Requirements

### Requirement: HUD elements

`craftorio_ui` SHALL draw HUD elements in its own HUD layer `craftorio_ui:hud`, above `minecraft:hotbar`. The elements
SHALL be a progress bar with a label, a line of text, and an icon. Each element SHALL have an owner mod, an id, an
anchor and an offset. Elements with the same anchor SHALL stack and SHALL NOT cover each other. Another mod SHALL be
able to hide the layer in `gui_layer_pre`, as a vanilla layer. F1 SHALL hide it.

#### Scenario: Two bars

- **WHEN** two mods show a progress bar at the same anchor
- **THEN** both bars show, one above the other

### Requirement: A HUD element has a time to live

Each HUD element SHALL have a time to live in ticks. The client SHALL remove an element when its time ends, when its
owner removes it, or when the player leaves the world. A new message with the same owner and id SHALL replace the
element and start its time again.

#### Scenario: A lost remove

- **WHEN** the server shows a bar with a time to live of 40 ticks and then sends nothing
- **THEN** the bar goes after 40 ticks

### Requirement: A progress bar moves between messages

A progress element SHALL have a value from 0 to 1 and MAY have a rate per tick. With a rate, the client SHALL move the
bar each frame from the last value it got, and SHALL NOT go past 1 or below 0.

#### Scenario: The rescue bar

- **WHEN** a rescue of 2 seconds starts and Knockout sends the bar with the value 0 and a rate of 1/40 per tick
- **THEN** the rescuer and the downed player see the bar fill smoothly in 2 seconds, each with their own label
