# PHASE 0 — Artifact 9: Execution Plan

**Project:** Tangerine-RS
**Artifact ID:** A9
**Audit mode:** Read-only (this plan is a proposal; nothing in it is executed in Phase 0)
**Audit date:** 2026-10-23
**Target:** macOS Apple Silicon, `aarch64-apple-darwin`

> **No implementation-time estimates are provided.** The brief prohibits arbitrary time estimates, and the evidence does not support them: the repository has no development history from which to derive a velocity, and the critical unknown (Phase 3) could invalidate the entire architecture. Phases are sequenced by **dependency and risk**, not by calendar.

---

## 0. Guiding Principles

1. **Resolve the cheapest unknowns first.** The four-item change set that makes the app launch is trivial. Do it before anything ambitious.
2. **Resolve the most expensive unknown before committing architecture.** The Finder mid-drag question (Phase 3) determines whether the product can exist as specified. It must be answered before Phase 4 designs a state machine around it.
3. **Build the fallback before the risky path.** Approach D (hotkey / persistent drop target) is cheap and guaranteed. Build it first so the product has a shippable interaction model regardless of Phase 3's outcome.
4. **One native dependency at a time, each behind a feature flag, each verified.** The planned media stack (FFmpeg, libheif, PDFium, ONNX) is where build risk concentrates.
5. **No phase begins before its predecessor's gate passes.** Gates exist to prevent compounding unverified assumptions.

---

## 1. Phase Overview and Dependency Graph

```text
Phase 1: macOS Environment Provisioning
    │  (disk space, toolchain confirmation, decisions recorded)
    ▼
Phase 2: Build and First Launch
    │  (Tauri integration; window opens)
    ▼
Phase 3: Finder Mid-Drag Feasibility          ◄── ARCHITECTURAL DECISION POINT
    │  (native spike; A/B/C/D viability determined)
    ▼
Phase 4: Radial HUD and Interaction Architecture
    │  (state machine, real overlay window, IPC contract)
    ▼
Phase 5: Conversion Engine
    │  (one category at a time, with tests)
    ▼
Phase 6: Hardening, Packaging and Distribution
    │  (security, entitlements, signing, notarisation)
    ▼
Phase 7+: Scope Expansion (deferred)
```

**Critical path:** 1 → 2 → 3 → 4 → 5 → 6.
**Parallelisable:** Phase 5's image work can begin during Phase 4 once the IPC contract is stable.

---

## 2. Phase 1 — macOS Environment Provisioning

### Objective

Prepare an environment in which Phase 2 can compile and launch without environmental surprises, and record the decisions that shape later phases.

### Scope

**In scope:**
- Disk space provisioning.
- Toolchain and system verification.
- Recording three decisions: distribution channel, modifier remapping, MSRV.
- Correcting documentation that misrepresents project state.
- Adding the missing `LICENSE`.

**Out of scope:**
- Any Rust source change beyond a manifest `rust-version` field.
- Any build attempt.
- Installing new tooling.

### Preconditions

- Repository at HEAD `5e96eeb`, clean working tree (verified).
- User approval for the one destructive action (removing `src-tauri/target/`).

### Work Packages

| ID | Work package | Mutating? | Detail |
|---|---|---|---|
| 1.1 | Free disk space | **Yes — destructive to build cache** | Remove `src-tauri/target/` (2.9 GiB, git-ignored, fully regenerable). Target: ≥ 15 GiB free. **Requires explicit user approval.** |
| 1.2 | Confirm toolchain | No | `rustc --version` ≥ 1.77; `cargo tauri --version` ≥ 2.0; `xcode-select -p` valid; `xcrun --find clang` resolves |
| 1.3 | Confirm system libraries | No | `pkg-config` present; record Homebrew `ffmpeg` and any `libheif` versions for future reference |
| 1.4 | Decide distribution channel | No (decision) | Direct `.dmg` + notarisation, or Mac App Store. **Determines entitlement strategy and whether Accessibility permission is permissible.** |
| 1.5 | Decide modifier remapping | No (decision) | Resolve the ⌘-drag-moves-files conflict (RISK-008). Recommend avoiding ⌘ and ⌥ entirely. |
| 1.6 | Decide MSRV | No (decision) | Recommend 1.77 (Tauri v2 minimum) or the actual tested floor |
| 1.7 | Record decisions | **Yes — doc file** | Write decisions to a short design-decisions document |
| 1.8 | Add `LICENSE` | **Yes — new file** | MIT text matching `Cargo.toml:6` |
| 1.9 | Correct the PRD's internal inconsistencies | **Yes — doc edit** | Tool count 26→32 (or a single enumerated list); remove or justify the 275 claim; document the modifier decision; note that §4.3 libraries are "proposed" not "used" |
| 1.10 | Correct the README | **Yes — doc edit** | Remove the false claim that `capabilities/default.json` enforces zero network access; mark build instructions as "aspirational until Phase 2 completes" |
| 1.11 | Correct the frontend's status claims | **Yes — UI text** | The "Live Offline Engine + Tauri v2 Ready" badge and "siap dikompilasi" claim are untrue; the fabricated IPC log entries mislead (RISK-045) |

> Work packages 1.9–1.11 touch tracked files. They are documentation and user-facing text corrections, not functional changes. If a stricter reading of "read-only" is preferred, defer them to Phase 2 — but RISK-045 argues for correcting them before further work proceeds on false premises.

### Dependencies

None. Phase 1 is the entry point.

### Expected Artifacts

- `artifacts/phase-1/DECISIONS.md` — distribution channel, modifier mapping, MSRV.
- `LICENSE`.
- Corrected `PRD.md`, `README.md`, and frontend status text.
- A disk-space report (`df -h .` before and after).

### Acceptance Criteria

- [ ] `df -h .` reports ≥ 15 GiB available.
- [ ] `rustc --version` ≥ 1.77 and `cargo tauri --version` ≥ 2.0 confirmed.
- [ ] `xcode-select -p` and `xcrun --find clang` both resolve.
- [ ] Distribution channel decision recorded.
- [ ] Modifier remapping decision recorded.
- [ ] MSRV decision recorded.
- [ ] `LICENSE` exists and matches the manifest declaration.
- [ ] `git status` shows only intended changes.

### GO / NO-GO Gate

**GO to Phase 2 when:**
- ≥ 15 GiB free disk.
- All three decisions recorded.
- Toolchain confirmed.

**NO-GO if:**
- Disk space cannot be freed (Phase 2 will fail on link).
- The distribution decision requires Mac App Store sandboxing that would forbid Accessibility permission *and* Phase 3 has not yet determined whether permission is avoidable — in which case, escalate before Phase 2.

### Rollback Considerations

| Action | Reversal |
|---|---|
| Remove `target/` | Fully regenerated by the next build |
| Add `LICENSE` | Delete file |
| Documentation edits | `git checkout` the files |
| Decisions | Amend the decisions document |

---

## 3. Phase 2 — Build and First Launch

### Objective

Turn the repository into a launching Tauri v2 application. **No product functionality is added.** The single question answered is: *can this project start a window?*

### Scope

**In scope:**
- Tauri build integration (`tauri-build`, `build.rs`).
- A real Tauri entry point.
- Icons and bundle configuration.
- Dependency trimming.
- First tests and CI.

**Out of scope:**
- Native drag interception (Phase 3).
- Multi-window UI architecture (Phase 4).
- Conversion work beyond what exists (Phase 5).
- Windows/Linux (deferred).

### Preconditions

- Phase 1 gate passed.
- Decisions from Phase 1 available.

### Work Packages

| ID | Work package | Detail | Addresses |
|---|---|---|---|
| 2.1 | Add `[build-dependencies] tauri-build` | `tauri-build = { version = "2", features = [] }` | RISK-003 |
| 2.2 | Rewrite `build.rs` | Call `tauri_build::build()` | RISK-002 |
| 2.3 | Add a Tauri entry point | `tauri::Builder::default().run(tauri::generate_context!())` in `main.rs`; preserve the demo logic in a `#[cfg(feature = "demo")]` block for reference | RISK-001 |
| 2.4 | Create `src-tauri/icons/` | `icon.icns`, `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.png` | RISK-021 |
| 2.5 | Add `bundle.icon` and fix `bundle.targets` | Icon array; targets → `["app","dmg"]` | RISK-021 |
| 2.6 | Trim dependencies | Reduce 33 direct deps to the 8 actually used plus `tauri`; reintroduce per feature | RISK-023 |
| 2.7 | Verify `cargo check` | Must exit 0 | Gate G-2a |
| 2.8 | Verify `cargo build` (debug) | Binary produced | Gate G-2b |
| 2.9 | Verify `cargo tauri dev` | Window opens, frontend renders | Gate G-2c |
| 2.10 | Verify HUD window instantiation | Temporarily show `radial-hud` by label; confirm it appears | Gate G-2d |
| 2.11 | Add unit tests | `WheelResolver::classify_path`, `resolve_non_destructive_output_path` (using `tempfile` fixtures) | RISK-036 |
| 2.12 | Add CI | `macos-14` (ARM64) workflow: `cargo check`, `cargo test`, `cargo clippy` | RISK-036, RISK-044 |
| 2.13 | Add `cargo-deny` | License and advisory policy | RISK-044 |
| 2.14 | Add `rust-version` | From Phase 1 decision | — |

### Dependencies

- Phase 1 complete.
- Work packages 2.1–2.3 are a single atomic change set — the app does not compile unless all three are applied together.

### Expected Artifacts

- Modified `Cargo.toml`, `Cargo.lock`, `build.rs`, `main.rs`, `tauri.conf.json`.
- New `src-tauri/icons/`.
- New `tests/` or in-file `#[cfg(test)]` modules.
- `.github/workflows/ci.yml`.
- `deny.toml`.
- `artifacts/phase-2/BUILD-REPORT.md` recording actual command output.

### Acceptance Criteria

- [ ] `cargo check` exits 0.
- [ ] `cargo build` produces `target/debug/tangerine-rs`.
- [ ] `cargo tauri dev` opens a window that loads `ui/index.html`.
- [ ] The `radial-hud` window can be shown programmatically.
- [ ] `cargo test` runs and passes at least 4 unit tests.
- [ ] `cargo clippy` warning count is recorded (not necessarily zero).
- [ ] `cargo tauri build` produces a `.app` bundle.
- [ ] CI passes on `macos-14`.

### GO / NO-GO Gate

**GO to Phase 3 when:**
- A window opens reproducibly via `cargo tauri dev`.
- The HUD window can be shown programmatically.
- At least the four minimum unit tests pass.

**NO-GO if:**
- Tauri cannot be integrated (would indicate a fundamental dependency/version problem requiring re-scoping).
- The bundle cannot be produced (would block Phase 6 and require investigation before proceeding).

### Rollback Considerations

All changes are reversible via Git. Preserve the original demo `main()` behind a feature flag rather than deleting it, so the resolver/engine demo remains runnable for reference.

---

## 4. Phase 3 — Finder Mid-Drag Feasibility

### Objective

**Determine empirically whether the product's core interaction is achievable on macOS.** This is the highest-risk phase and the only one whose outcome can invalidate the product specification.

### Scope

**In scope:**
- A standalone native test harness (Swift or Rust+`objc2`), deliberately **outside Tauri**.
- Four probes: event detection, pasteboard readability, drop-destination behaviour, and the guaranteed-fallback approach.
- A written findings report.

**Out of scope:**
- Tauri integration.
- Conversion logic.
- Visual design.
- Windows/Linux.
- Any shipping code.

### Preconditions

- Phase 2 gate passed (so the eventual integration path is known to work).
- Phase 1 decisions recorded (especially whether Accessibility permission is acceptable for the chosen distribution channel).

### Work Packages

| ID | Work package | Answers |
|---|---|---|
| 3.1 | Build Approach D baseline: global hotkey + persistent drop target | Guaranteed fallback exists (RISK-006, RISK-048 mitigation) |
| 3.2 | Probe: global event detection (`NSEvent` monitor, then `CGEventTap`) | Can a drag be detected? Which TCC permission is needed? (RISK-007) |
| 3.3 | Probe: modifier state from mouse event flags | Can Input Monitoring be avoided? (RISK-007) |
| 3.4 | Probe: drag pasteboard readability during a live Finder drag | **RISK-004 — the critical unknown** |
| 3.5 | Probe: `draggingEntered:` on a window shown mid-drag | **RISK-005 — the second critical unknown** |
| 3.6 | Probe: does showing a window cancel the drag? | RISK-006 |
| 3.7 | Probe: file-promise drags | RISK-046 |
| 3.8 | Execute the 14-scenario test matrix (A4 §9.2) | Full feasibility picture |
| 3.9 | Write `artifacts/phase-3/FEASIBILITY-FINDINGS.md` | Decision input |

### Dependencies

- Phase 2 gate.
- **Cannot be skipped or simulated.** The entire value of this phase is empirical evidence.

### Expected Artifacts

- A throwaway native harness (not committed to the product source tree, or committed under `spikes/` clearly marked).
- `artifacts/phase-3/FEASIBILITY-FINDINGS.md` containing, for each of the 14 test scenarios: pass/partial/fail, observed behaviour, timing measurements, permission prompts encountered, and raw log excerpts.
- A recommendation: Approach A, B, C, or D — with evidence.

### Acceptance Criteria

- [ ] All 14 test scenarios executed and recorded.
- [ ] The pasteboard question (RISK-004) answered definitively: populated? readable cross-process? blocking?
- [ ] The `draggingEntered:` question (RISK-005) answered definitively.
- [ ] The required TCC permission(s) identified, with the exact failure mode when absent.
- [ ] Timing measured: modifier press → detection → payload available → HUD painted.
- [ ] Approach D demonstrated working.
- [ ] A clear recommendation issued.

### GO / NO-GO Gate

This gate has **three outcomes**, not two:

**GO (Approach A or B viable):** proceed to Phase 4 with the proven approach.

**CONDITIONAL GO (degraded but shippable):** proceed to Phase 4, but revise the PRD's interaction model to match reality (e.g. wheel appears with generic slices, narrows on arm; or an extra cursor movement is required).

**NO-GO (both A and B fail):** **stop and re-scope.** Adopt Approach D as the product's interaction model, revise the PRD's "zero-click" claim, and re-plan Phase 4 around a hotkey/drop-target UX. Do **not** proceed to Phase 4 pretending the original premise holds.

### Rollback Considerations

Phase 3 produces a spike and a report; no product code is modified. Rollback is simply discarding the spike. The **decision**, however, is not reversible in the same sense — it determines the product's shape.

---

## 5. Phase 4 — Radial HUD and Interaction Architecture

### Objective

Build the real interaction layer: a genuine overlay window driven by the proven Phase 3 mechanism, with a coherent state machine and a correct IPC contract.

### Scope

**In scope:**
- Module extraction from `main.rs`.
- The drag state machine.
- A real transparent overlay window at the cursor.
- The IPC contract (fixed).
- Tray icon and accessory activation policy.
- Offline hardening of the frontend (vendoring, CSP).
- Multi-display and Retina handling.

**Out of scope:**
- Real conversion providers beyond images (Phase 5).
- Media pipelines.
- Windows/Linux.

### Preconditions

- Phase 3 gate passed with a clear approach.
- Phase 1 modifier decision recorded.

### Work Packages

| ID | Work package | Addresses |
|---|---|---|
| 4.1 | Extract modules: `domain/`, `interaction/`, `platform/`, `convert/`, `actions/`, `ipc/`, `lifecycle/`, `diagnostics/` | RISK-028 |
| 4.2 | Unify slice IDs in one module; align frontend and backend | RISK-009 |
| 4.3 | Add `#[serde(rename_all = "camelCase")]`; register `execute_slice_action` | RISK-009 |
| 4.4 | Replace the silent-success fallback with an explicit error | RISK-010 |
| 4.5 | Redesign `OsDragInterceptor` as a session-lifecycle event sink | RISK-029 |
| 4.6 | Implement the Phase-3-proven macOS platform layer inside Tauri | RISK-004, RISK-005, RISK-006, RISK-047 |
| 4.7 | Implement the drag state machine (A7 target model) | — |
| 4.8 | Real overlay window: transparent, frameless, always-on-top, non-activating, cursor-positioned | RISK-039, RISK-040, RISK-047 |
| 4.9 | Window-label branching so the HUD renders only the wheel | RISK-040 |
| 4.10 | Tray icon + accessory activation policy (no Dock icon) | — |
| 4.11 | Multi-display and Retina coordinate conversion | — |
| 4.12 | Vendor Tailwind and fonts; remove all CDN references | RISK-011 |
| 4.13 | Add a restrictive CSP | RISK-011, RISK-014 |
| 4.14 | Validate IPC paths against the active drop session | RISK-013 |
| 4.15 | Structured logging (`tracing`) and diagnostics | — |
| 4.16 | Resolve the `objc2`/`core-graphics` duplicate-major issue | RISK-022 |
| 4.17 | Instrument HUD latency; record the real number | RISK-032 |
| 4.18 | Align modifier handling with the Phase 1 decision | RISK-008 |

### Dependencies

- 4.2–4.5 must precede 4.6 (the platform layer is written against the redesigned trait).
- 4.12–4.14 must precede any user-facing privacy claim.
- 4.16 must precede 4.6 (native code needs a single `objc2` major).

### Expected Artifacts

- Restructured `src-tauri/src/` tree.
- A working overlay HUD driven by real OS drags.
- Vendored `ui/` assets with no remote references.
- `artifacts/phase-4/INTERACTION-SPEC.md` documenting the state machine as built.
- `artifacts/phase-4/PERFORMANCE.md` with measured latency.

### Acceptance Criteria

- [ ] Pressing the trigger during a Finder drag shows the wheel at the cursor.
- [ ] The wheel shows correct, contextually filtered slices for the dragged files.
- [ ] Dropping on a slice dispatches the correct action and returns a real result or a real error.
- [ ] Cancelling hides the wheel and leaves Finder unaffected.
- [ ] The HUD does not steal focus or cancel the drag.
- [ ] Multi-display drags position correctly.
- [ ] `ui/` contains no remote URLs; the app renders fully offline.
- [ ] CSP is active and does not break `withGlobalTauri`.
- [ ] Measured HUD latency is recorded (whatever it is).
- [ ] No `ok: true` is returned for an unrecognised action.

### GO / NO-GO Gate

**GO to Phase 5 when:**
- The end-to-end interaction works: drag → trigger → wheel → drop → action.
- The app functions with no network connection.
- Latency has been measured and is either within an acceptable budget or the target has been formally revised.

**NO-GO if:**
- The HUD cannot be shown without cancelling the drag (would require returning to Phase 3 with a different approach).
- The overlay cannot be made non-activating (would force Approach C, requiring re-planning).

### Rollback Considerations

Module extraction is mechanical and reversible. The interaction architecture is not — once the state machine is built against a proven mechanism, reverting means redoing Phase 3's decision.

---

## 6. Phase 5 — Conversion Engine

### Objective

Build real conversion capability, one category at a time, each with tests and filesystem-safety guarantees.

### Scope

**In scope:**
- Filesystem-safety fixes (FS-01, FS-02, FS-03, RES-01, RES-02).
- The subprocess wrapper.
- The format registry.
- Image category completion.
- Then, in priority order: archives, PDF, documents, audio, video.

**Out of scope:**
- On-device AI (deferred to Phase 7+).
- Windows/Linux providers.

### Preconditions

- Phase 4 gate passed.
- FFmpeg licensing resolved (RISK-025) **before** any video/audio work.
- Archive safety controls designed (RISK-043) **before** extraction is implemented.

### Work Packages

**5A — Safety foundation (must precede all providers)**

| ID | Work package | Addresses |
|---|---|---|
| 5A.1 | `persist` → `persist_noclobber` | RISK-016 |
| 5A.2 | Atomic name claiming via `OpenOptions::create_new` | RISK-017 |
| 5A.3 | Make the compression path atomic | RISK-015 |
| 5A.4 | Add `fsync` before persist and after rename | FS-05 |
| 5A.5 | Image dimension and pixel-count limits | RISK-018 |
| 5A.6 | Memory-aware rayon pool sizing | RISK-019 |
| 5A.7 | Subprocess wrapper: args-array, timeout, cancellation, exit code, stderr capture | RISK-041 |
| 5A.8 | Cancellation mechanism end-to-end (token + IPC command) | — |
| 5A.9 | Filesystem-safety test suite (collisions, races, symlinks, read-only dirs, non-UTF-8) | RISK-036 |
| 5A.10 | Magic-byte detection using the already-declared `infer` crate | REQ-031 |

**5B — Format registry**

| ID | Work package | Addresses |
|---|---|---|
| 5B.1 | A generated, testable conversion matrix replacing the PRD's unverifiable "275" claim | RISK-037 |
| 5B.2 | Per-format quality policy (defaults, colour space, metadata preservation) | DOC-8 |

**5C — Providers, one at a time**

| Order | Category | Rationale |
|---|---|---|
| 5C.1 | Image completion (HEIC decision, EXIF, crop, resize) | Already partially implemented; highest value per effort |
| 5C.2 | Archives (with bomb protections) | Purely Rust crates; no native deps; high utility |
| 5C.3 | PDF (merge, split, compress, render) | `lopdf`/`printpdf`; PDFium only if rendering needed |
| 5C.4 | Documents / spreadsheets / e-books / subtitles | Pure Rust crates |
| 5C.5 | Audio | Needs a codec decision (symphonia is decode-only) |
| 5C.6 | Video | **Blocked on FFmpeg licensing** |

Each provider requires: unit tests, fixtures, a filesystem-safety test, and a documented failure mode.

### Dependencies

- 5A before any of 5C.
- 5B before 5C (the registry drives dispatch).
- RISK-025 (FFmpeg licensing) resolved before 5C.6.
- RISK-043 (archive safety) designed before 5C.2.

### Expected Artifacts

- `src-tauri/src/convert/` with providers and registry.
- `tests/` with fixtures and safety tests.
- `artifacts/phase-5/CONVERSION-MATRIX.md` (generated).
- `artifacts/phase-5/FILESYSTEM-SAFETY.md` documenting the guarantees and their tests.

### Acceptance Criteria

- [ ] No output operation can overwrite an existing file, including under concurrency (proven by test).
- [ ] A cancelled conversion leaves no output file and no temp residue (proven by test).
- [ ] A crash mid-write cannot leave a corrupt file at the final path (proven by test).
- [ ] Oversized images are rejected with a clear error rather than exhausting memory.
- [ ] Every subprocess has a timeout and a cancellation path.
- [ ] The conversion matrix is generated from code, not asserted in prose.
- [ ] Each implemented format has at least one round-trip test.

### GO / NO-GO Gate

**GO to Phase 6 when:**
- The safety foundation is complete and tested.
- At least the image and archive categories are functional with tests.
- No known overwrite or corruption path exists.

**NO-GO if:**
- Any filesystem-safety test fails.
- FFmpeg licensing is unresolved and video work is attempted anyway.

---

## 7. Phase 6 — Hardening, Packaging and Distribution

### Objective

Make the application safe, distributable, and honest about its guarantees.

### Scope

- Entitlements (sandbox, network denial, file access).
- `Info.plist` usage descriptions.
- Hardened Runtime and notarisation.
- Offline verification.
- Performance measurement against PRD targets.
- Third-party attribution.

### Preconditions

- Phase 5 gate passed.
- Phase 1 distribution decision.

### Work Packages

| ID | Work package | Addresses |
|---|---|---|
| 6.1 | Author `.entitlements`: app-sandbox, **omit** `network.client`, appropriate file access | RISK-012 |
| 6.2 | Add `Info.plist` usage descriptions for Accessibility/Input Monitoring if required | RISK-007 |
| 6.3 | Enable Hardened Runtime | — |
| 6.4 | Code-sign and notarise; produce a distributable `.dmg` | — |
| 6.5 | Verify offline empirically: `nettop` during a full conversion in the sandboxed build | RISK-011 |
| 6.6 | Measure idle memory and CPU; compare to PRD targets; revise targets if disproven | RISK-033, RISK-034 |
| 6.7 | Measure end-to-end conversion time | RISK-032 |
| 6.8 | Add third-party license attribution (`cargo-about`) | LIC-01 |
| 6.9 | Resolve the product name | RISK-027 |
| 6.10 | Full regression run of all tests | RISK-036 |

### Expected Artifacts

- `src-tauri/Entitlements.plist`, `Info.plist` overrides.
- Signed, notarised `.dmg`.
- `artifacts/phase-6/OFFLINE-VERIFICATION.md` with `nettop` evidence.
- `artifacts/phase-6/PERFORMANCE-RESULTS.md` with measurements and revised targets.
- `THIRD-PARTY-LICENSES.md`.

### Acceptance Criteria

- [ ] Sandboxed build performs a full conversion with zero outbound network connections observed.
- [ ] `.dmg` installs and launches on a clean Mac.
- [ ] No security warning beyond the standard Gatekeeper prompt.
- [ ] Performance numbers measured and either meet the PRD or the PRD is revised with evidence.
- [ ] All third-party licenses attributed.

### GO / NO-GO Gate

**GO to release** when all acceptance criteria are met and the offline guarantee is *demonstrated*, not asserted.

**NO-GO if** any network connection is observed during processing — the product's central privacy claim would be false.

---

## 8. Phase 7+ — Deferred Scope

Explicitly **not** planned in detail. Recorded so they are not forgotten and not accidentally started.

| Item | Why deferred |
|---|---|
| Windows implementation | Requires its own feasibility work (OLE `IDropTarget`, low-level hooks); should follow macOS proof |
| Linux X11 implementation | XDND timing is its own research problem |
| Linux Wayland | Global cursor coordinates are deliberately restricted; `wlr-layer-shell` is compositor-specific. **Requires a separate feasibility assessment and likely a re-scoped UX.** |
| On-device AI redaction (ONNX) | Model licensing, binary provenance, and `ort-sys` supply-chain review unresolved |
| Background removal | Requires a model; same concerns |
| Photo editing (exposure, filters) | Non-core; large surface |
| Annotate / collage / add-background | Non-core |
| Video redaction / frame export | Depends on the video pipeline existing first |
| Micro-editor windows for video trim | Depends on the video pipeline |
| Settings persistence and shortcut rebinding | Needed eventually; not blocking |
| Auto-launch at login | Polish |
| iCloud / cloud anything | **Contradicts the product's privacy premise — should remain permanently out of scope** |

---

## 9. Cross-Phase Concerns

### 9.1 Decision log

Three decisions from Phase 1 propagate through every later phase and must not be silently revisited:

| Decision | Impacts | If changed later |
|---|---|---|
| Distribution channel (direct vs MAS) | Entitlements, permission permissibility, review risk | Re-do Phase 6 |
| Modifier mapping | Phase 4 interaction design, Phase 3 test scenarios | Re-do Phase 4 interaction layer |
| MSRV | CI matrix, dependency selection | Manifest change; low cost |

### 9.2 Traceability

Every work package above maps to a `REQ-` in A3 or a `RISK-` in A8. The mapping should be maintained as work proceeds so that Phase 0's evidence chain remains auditable.

### 9.3 What must never happen

| Anti-pattern | Why |
|---|---|
| Skipping Phase 3 | The architecture would be built on an unproven assumption |
| Declaring the offline guarantee without `nettop` evidence | The claim is currently false; asserting it again repeats the defect |
| Reporting PRD performance targets as met without measurement | They are unverified; three of them are likely unattainable |
| Implementing Windows/Linux before macOS is proven | Would multiply unverified work |
| Enabling `local-ai-redact` without provenance review | `ort-sys` may fetch binaries |
| Shipping FFmpeg without resolving GPL/LGPL | Licensing conflict with MIT distribution |
| Treating the frontend's synthetic demo as evidence of backend function | The demo fabricates success |

---

## 10. Summary

**The plan's shape is dictated by one insight: the project's difficulty is not evenly distributed.**

Getting the application to launch is a four-item change set — small, well-understood, low-risk. That is Phase 2, and it can be completed quickly.

Determining whether the product's core interaction is possible is a research question with an unknown answer, and it gates everything that follows. That is Phase 3, and it must not be skipped, simulated, or assumed.

Everything after that is substantial but conventional engineering: a state machine, a window, a format registry, a set of providers, packaging. The risk there is volume, not uncertainty.

The plan therefore front-loads the cheap win (Phase 2) to establish a working baseline, then spends its effort on the genuine unknown (Phase 3), then builds outward from a proven foundation.

---

*End of Artifact 9.*
