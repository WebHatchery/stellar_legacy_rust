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
