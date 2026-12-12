# Stellar Legacy TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Preserve achievement data on read failure.** `src/achievements.rs::load` defaults on
  every read error. Distinguish missing/corrupt/unreadable data, report failures, and avoid replacing
  a damaged registry before explicit recovery.

- [ ] **P1 — Diagnose missing textures and audio.** Handle ignored asset-pack/texture load results
  in `src/game.rs` and sound decoding in `src/audio.rs`. Keep deliberate fallbacks but name failed
  assets and expose essential-art failures without crashing the campaign.

- [ ] **P2 — Make preference recovery explicit.** `src/settings.rs` defaults on onboarding,
  delegation, and display load failures. Preserve first-run behaviour while reporting corrupt or
  unreadable values and retaining the last valid settings.

- [ ] **P2 — Verify multi-store homecoming recovery.** Use `src/game/actions/homecoming.rs` and
  `src/game/checkpoints.rs` to exercise campaign/Chronicle writes when either store fails. Repair
  any reproduced divergence so retry/reload cannot lose or apply a recovery choice twice; preserve
  the existing checkpoint failure notification.

- [ ] **P2 — Exercise the voyage lifecycle with agent input.** Run charter/refit -> departure ->
  council/crisis -> mission -> homecoming -> next voyage with save/reload at transitions, including
  dense dynasty/project views and larger text. Fix reproduced inaccessible decisions or
  modal-release leakage.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `shared_settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Bridge and instruments** (`src/ui/bridge.rs`, `src/ui/dashboard.rs`, `src/ui/ship_schematic.rs`, `src/ui/time_controls.rs`, `src/ui/dashboard/instruments.rs`).
  Gauge rows, navigation and right rail repeat status. Drop nested instrument
  surrounds and defer healthy subsystem trends. Enlarge the schematic with urgent
  failures, reserves and time controls. Check paused crisis and long voyage.

- [ ] **Agenda and work** (`src/ui/agenda.rs`, `src/ui/agenda/work_board.rs`, `src/ui/agenda/readiness_panel.rs`, `src/ui/authority_modal.rs`).
  Remove empty authority cards and repeated readiness bands. Keep current watch,
  bottleneck and labor consequence beside assignment. Expand backlog and mandate
  detail on tap. Verify understaffed and blocked orders.

- [ ] **Chart and departure** (`src/ui/chart.rs`, `src/ui/mission.rs`, `src/ui/prep/provisioning.rs`, `src/ui/prep.rs`, `src/ui/navigation.rs`).
  Defer completed contracts and alternative route prose. Remove repeated provision
  plates. Pair one destination with obligations, travel time, shortage and launch.
  Check insufficient food and obstacle diversion.

### P2

- [ ] **Drydock and market** (`src/ui/ship_builder.rs`, `src/ui/market.rs`, `src/ui/subsystems.rs`).
  Replace parallel module dossiers with category rows and one installed versus
  proposed comparison. Drop repeated installed badges. Keep price, tier and refit
  action. Check max tier and unaffordable replacement.

- [ ] **Dynasties, council and events** (`src/ui/crew_dynasty.rs`, `src/ui/crew_dynasty/people.rs`, `src/ui/crew_dynasty/factions.rs`, `src/ui/event_modal/council.rs`, `src/ui/event_modal.rs`).
  Strip repeated faction headers and defer genealogy. Keep current speaker,
  affected people and consequences beside choices. Check succession, deadlock and
  long event.

- [ ] **Chronicle and homecoming** (`src/ui/chronicle.rs`, `src/ui/chronicle/timeline.rs`, `src/ui/debrief.rs`, `src/ui/game_over.rs`).
  Remove empty ledger frames and collapse trend graphs. Lead with outcome and
  unresolved obligations, opening one generation or mission record. Check loss and
  centuries of entries.

### P3

- [ ] **Entry and lessons** (`src/ui/main_menu.rs`, `src/ui/main_menu/new_game.rs`, `src/ui/tutorial.rs`, `src/ui/help.rs`).
  Remove duplicate welcome rules and defer reference text to Help. Keep identity,
  charter and start or resume prominent. Verify first watch and tutorial
  dismissal.
