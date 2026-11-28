# Last Assembly TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Exercise autosave failure and retry.** Inject a real storage failure during a run,
  check the last durable save survives, then restore storage and verify Retry Save clears the warning
  and persists the current run. Repeat in the browser with pointer and touch input.

- [ ] **P1 — Preserve save recovery at run end.** Carry an unresolved autosave failure into the
  result/exit flow so the player can retry or make an informed decision before leaving the run.

- [ ] **P1 — Validate loaded factory content before play.** Add semantic checks around
  `src/data/mod.rs::GameData::load` for map routes, pads, sectors, enemies, tower/upgrades, unlock
  references, and nonnegative balance ranges. Return source-labelled errors rather than deferring
  checks to test-only code.

- [ ] **P1 — Isolate gameplay randomness from particles.** Separate combat, scavenging, and
  sector-damage RNG from cosmetic draws; save/resume must not alter future outcomes merely because
  effects or reduced motion differ.

- [ ] **P1 — Finish UI intent ownership.** Have gameplay panels, menu/results, overlays, and
  Settings return actions to one dispatcher instead of mutating state or saving during drawing;
  preserve current modal input guards.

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
  workforce, specialization, vault, pause, and results at 1280x720 and 640x360, plus portrait
  recovery. Check pan/pinch, resize picking, save failure, and overlay ownership in a local browser
  build.
