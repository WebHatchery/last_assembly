# Last Assembly TODO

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

- [ ] **Wave and beacon** (`src/state/gameplay/render_hud.rs`, `src/state/gameplay/render_hud/beacon_panel.rs`, `src/state/gameplay/ui_advice/alerts.rs`, `src/state/gameplay/render_map.rs`).
  Resource rates, beacon detail and alerts crowd the lit route. Collapse stable
  rates and remove individual stat surrounds. Keep wave timing, core condition,
  power deficit and urgent breaks on one edge. Check corruption and beacon
  activation at 640×360.

- [ ] **Build and tower** (`src/ui/build_panel.rs`, `src/state/gameplay/render_panels/context_slot.rs`, `src/state/gameplay/render_panels/context_tower.rs`, `src/state/gameplay/ui/placement.rs`).
  Replace the wide repeated context plates with one selection by a free edge.
  Defer upgrades until placed. Keep scrap, power, range, valid socket and cancel
  clear of the path. Check blocked slots and research locks.

### P2

- [ ] **Deep factory and workforce** (`src/state/gameplay/render_map/circuit_board.rs`, `src/state/gameplay/render_panels/context_factory.rs`, `src/state/gameplay/render_panels/context_building.rs`, `src/state/gameplay/render_panels.rs`).
  Strip nested production frames and defer unrelated recipes. Pair selected
  circuit with staffing, input shortage and output change. Verify unpowered and
  specialized rooms.

- [ ] **Coach, pause and results** (`src/state/gameplay/ui/overlays.rs`, `src/state/results.rs`).
  Remove duplicate awakening banners and collapse run statistics behind the cause
  of loss. Keep a single tutorial target, resume or return in the active layer.
  Check pause mid-lesson and final wave.

### P3

- [ ] **Title** (`src/state/menu.rs`).
  Leave the industrial background open. Remove secondary framing and defer premise
  text beyond entry. Check start and continue.

## Other project tasks

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Exercise autosave failure and retry.** Inject a real storage failure during a run,
  check the last durable save survives, then restore storage and verify Retry Save clears the warning
  and persists the current run. Repeat in the browser with pointer and touch input.

- [ ] **P1 — Preserve save recovery at run end.** Carry an unresolved autosave failure into the
  result/exit flow so the player can retry or make an informed decision before leaving the run.

- [ ] **P1 — Validate loaded factory content before play.** Add semantic checks around
  `src/data/mod.rs::GameData::load` for map routes, pads, sectors, tower/upgrades, unlock
  references, and nonnegative balance ranges. Propagate source-labelled load errors through startup
  instead of panicking; enemy definitions now have runtime semantic checks.

- [ ] **P1 — Isolate gameplay randomness from particles.** Separate combat, scavenging, and
  sector-damage RNG from cosmetic draws; save/resume must not alter future outcomes merely because
  effects or reduced motion differ.

- [ ] **P1 — Finish UI intent ownership.** Have gameplay panels, menu/results, overlays, and
  Settings return actions to one dispatcher instead of mutating state or saving during drawing;
  preserve current modal input guards.

- [ ] **P2 — Resolve the headless gameplay test failures.** `..\rust_management\cargo.ps1 test`
  currently fails nine gameplay tests because `GameplayState::new` calls Macroquad's `screen_width`
  without an initialized graphics context. Align retained tests with the prototype testing policy
  and verify the full suite.

- [ ] **P2 — Add two authored route layouts.** Extend the map data and selection flow with distinct
  paths/powered-pad decisions, then add start-under-assault and multi-beacon variants with clear
  briefing and completion conditions.

- [ ] **P2 — Finish directive and audio feedback.** Add three compact directive insignia and
  procedural/repository-owned beacon, breach, tower-fire, and sector-start cues connected to
  existing volume and reduced-motion settings.

- [ ] **P2 — Finish source/data boundaries.** Add a library seam, move policy-eligible tests/helpers
  into `tests/`, extract large capture/map-render functions, remove unused pad parameters, and
  externalize depth/directive tuning and remaining fallback labels.

- [ ] **P2 — Verify factory controls with agent input.** Exercise build/cancel, systems, beacon,
  workforce, specialization, vault, pause, and results at 1920x1080. Check pan/pinch, picking,
  save failure, and overlay ownership in a local browser build.

## Desktop resolution and Settings

- [x] The native configuration requests 1920x1080, and the default hidden capture ran with no size overrides. This Windows host produced a 1904x1022 client framebuffer because window decorations consume space. I left the request unchanged rather than oversize the window or enable fullscreen by default.
- [x] The title button opens the shared full-window page; the pause menu shows its toolkit Settings entry, and the in-game settings capture opens the same page. It includes Fullscreen, autosave, starting speed, and the next-run tutorial choice. Settings and gameplay fit at the default client capture size and at 1280x720.
- [ ] Manual pointer-click alignment and applying/reverting Fullscreen remain unverified: the hidden capture does not inject clicks and deliberately stays windowed. A fresh profile was not used; captures read existing settings without changing them.
