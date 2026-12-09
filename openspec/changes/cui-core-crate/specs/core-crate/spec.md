## ADDED Requirements

### Requirement: The crate builds as a core without the native mod

The crate `craftorio-ui` SHALL have no Cargo features (Horizon refuses a native mod with them). For the target
`wasm32`, the crate SHALL compile no `#[horizon_mod]`, no hook impl and no demo. It SHALL keep the same public API
as the native build for the parts that it compiles (`server`, `client`, `menu`, `text`, `tree`, `event`, `layout`,
`draw`, `view` and the re-exports of the crate root).

#### Scenario: A host builds the core in

- **WHEN** a WebAssembly mod names `craftorio-ui` and has its own `#[horizon_mod]`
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
`hooks::FORWARDS` SHALL list the names of the functions that every host needs, and `hooks::forwards(ids)` the names
that a host with `ids` needs.

#### Scenario: A missed forward is found by a test

- **WHEN** a host's `src/lib.rs` does not call `hooks::screen_mouse_button_released_pre`
- **THEN** the host's forward test fails and names that hook

### Requirement: The ids turn on the parts a host needs

`Ids::of(host)` SHALL turn on no command, no HUD layer and no demo. `Ids::with_commands` SHALL turn on the command
`/<host>`, and `Ids::with_hud` the HUD layer. Without the HUD layer, `server::hud` and `server::hud_remove` SHALL
send nothing and give `UiError::NoHud`. `Ids::native()` SHALL turn on the command, the HUD layer and the demo.

#### Scenario: Idols' build

- **WHEN** a host registers with `Ids::of("craftorio_idols")`
- **THEN** the host has no command of CUI, registers no GUI layer, and `server::hud` gives `UiError::NoHud`

### Requirement: The core's texts go to the host

The core SHALL give its own text keys (no `demo` keys) with their texts in en, ru and uk through `lang::core()`. The
keys SHALL keep the prefix `craftorio_ui.`. A host SHALL copy them into its own lang files.

#### Scenario: A host's lang files

- **WHEN** the host's test compares its lang files with `lang::core()`
- **THEN** each key of the core is in the host's en, ru and uk files with the same text
