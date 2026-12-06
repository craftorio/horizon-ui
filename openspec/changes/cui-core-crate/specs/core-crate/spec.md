## ADDED Requirements

### Requirement: The crate builds as a core without the native mod

The crate `craftorio-ui` SHALL have a Cargo feature `native-mod`, on by default. Without `native-mod`, the crate
SHALL compile no `#[horizon_mod]` and no hook impl. It SHALL keep the same public API as the native build for the
parts that it compiles (`server`, `client`, `menu`, `text`, `tree`, `event`, `layout`, `draw`, `view` and the
re-exports of the crate root).

#### Scenario: A host builds the core in

- **WHEN** a mod names `craftorio-ui` with `default-features = false` and has its own `#[horizon_mod]`
- **THEN** the mod builds, and its module has one mod entry point: its own

#### Scenario: A dependent of the native mod

- **WHEN** Knockout builds against the new `craftorio-ui` with no change to its own files
- **THEN** it builds, and it calls `craftorio_ui::server::attach` by the same path as before

### Requirement: The ids come from the host

The core SHALL take the host's ids in `hooks::register`. `Ids::of(host)` SHALL give the payload ids `<host>:cui_s2c`
and `<host>:cui_c2s`, the mod screen id `<host>`, the HUD layer id `<host>:cui_hud` and the command root `<host>`.
The core SHALL use these ids for every registration, every payload it sends, every check of the open mod screen,
and the HUD layer. The core SHALL NOT register anything in a namespace that is not the host's.

#### Scenario: Idols as the host

- **WHEN** `craftorio_idols` calls `hooks::register` with `Ids::of("craftorio_idols")`
- **THEN** the core registers the payload channels `craftorio_idols:cui_s2c` and `craftorio_idols:cui_c2s`, and
  nothing named `craftorio_ui:*`

#### Scenario: A second set of ids

- **WHEN** `hooks::register` runs a second time with other ids
- **THEN** the core keeps the first ids and writes one log line that names both

### Requirement: The native mod behaves as today

With `native-mod`, the crate SHALL be the native mod `craftorio_ui` with `Ids::native()`: the payload ids
`craftorio_ui:s2c` and `craftorio_ui:c2s`, the mod screen id `craftorio_ui`, the HUD layer `craftorio_ui:hud`, the
command `/craftorio_ui` with all its subcommands, and the demo. Its wire format, its hooks and its texts SHALL NOT
change.

#### Scenario: Knockout's body menu

- **WHEN** a player opens a downed player's body with Knockout on a server with the new native `craftorio_ui`
- **THEN** the body menu shows the same widgets as before, and its buttons work

#### Scenario: The demo

- **WHEN** an operator runs `/craftorio_ui demo`
- **THEN** the demo screen opens with every widget, as before

### Requirement: The host forwards each hook

The core SHALL have a public module `hooks` with one function for each hook it needs. Each function SHALL take the
hook's own host and event. A function of an input hook SHALL give back the `Flow` that the host returns.
`hooks::FORWARDS` SHALL list the names of the functions that the enabled features need.

#### Scenario: A missed forward is found by a test

- **WHEN** a host's `src/lib.rs` does not call `hooks::screen_mouse_button_released_pre`
- **THEN** the host's forward test fails and names that hook

### Requirement: Features cut what a host does not need

The crate SHALL have the features `commands` (the command of the host), `hud` (the HUD layer and the HUD API) and
`demo` (the demo, which needs `commands` and `hud`). `native-mod` SHALL turn on all three. Without `hud`, the HUD API
SHALL NOT be compiled.

#### Scenario: Idols' build

- **WHEN** a host builds the core with no features
- **THEN** the host has no command of CUI, registers no GUI layer, and has no `server::hud`

### Requirement: The core's texts go to the host

The core SHALL give its own text keys (no `demo` keys) with their texts in en, ru and uk through `lang::core()`. The
keys SHALL keep the prefix `craftorio_ui.`. A host SHALL copy them into its own lang files.

#### Scenario: A host's lang files

- **WHEN** the host's test compares its lang files with `lang::core()`
- **THEN** each key of the core is in the host's en, ru and uk files with the same text
