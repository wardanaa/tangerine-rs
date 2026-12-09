# PHASE 0 — Artifact 10: Executive Summary and Handoff

**Project:** Tangerine-RS
**Artifact ID:** A10 — primary handoff document
**Audit mode:** Read-only
**Audit date:** 2026-10-23
**Repository:** `/Users/wardana/Downloads/tangerine-rs`
**HEAD:** `5e96eeb3ae0156f6251898580f0269bf7265d8cb`
**Target:** macOS Apple Silicon (`aarch64-apple-darwin`), MacBook Air M2 class

---

## 1. Executive Summary

Tangerine-RS is a Rust/Tauri v2 project intended to become an offline, zero-click, mid-drag file converter for macOS. Phase 0 was commissioned to establish its actual condition before any implementation work.

**The repository is a UX prototype, not an application.**

The frontend (`ui/index.html`, 1,475 lines) is a genuinely well-built interactive demonstration of the intended interaction: a real radial wheel with correct SVG slice geometry, working hit-testing, contextual format filtering, mixed-selection detection, and hover feedback. It runs entirely on synthetic in-memory data and cannot touch the filesystem.

The backend (`src-tauri/src/main.rs`, 783 lines) contains a sound domain model, a working contextual resolver, and a real non-destructive image conversion path with a binary-search compressor. It also contains **no reference to the Tauri framework whatsoever**. The `main()` function prints one line and exits.

The application cannot launch. That is the single most important fact in this report.

Beyond launchability, the product's defining capability — reading a Finder drag payload mid-drag — **exists only as a comment**. All three OS interceptors are stubs returning empty vectors. The four macOS crates that would implement it are declared in the manifest and referenced nowhere in the code.

Three findings deserve emphasis above all others:

1. **The distance to a launching window is small.** Four changes — a build dependency, one function call in `build.rs`, a real entry point, and icons — stand between this repository and `cargo tauri dev` opening a window. This is not a rewrite.

2. **The distance to a working product is large.** Ten of eleven declared conversion categories have no code. Seventeen of thirty-two declared tools require a media pipeline that does not exist. There are zero tests.

3. **The central technical assumption is unverified.** The PRD asserts that macOS exposes Finder drag payloads via `NSPasteboardNameDrag` from the moment a drag begins, readable by another process. Nothing in the repository or in this audit supports or refutes that claim. If it is false, the product as specified cannot be built, and the interaction model must change.

The correct next step is not to build features. It is to **make the application launch (Phase 2), then empirically test the drag assumption (Phase 3)** before committing any architecture to it.

---

## 2. Actual Repository Condition

### 2.1 Classification

> **A single-session documentation-plus-scaffold repository containing a complete interactive frontend UX prototype and a non-integrated Rust skeleton. It is not a working application, not a partial implementation, and not a buildable Tauri app.**

### 2.2 Evidence summary

| Attribute | Finding |
|---|---|
| Tracked files | 11 |
| Commits | 4, spanning ~20 minutes on one day; three are chore commits |
| Working tree | Clean; no untracked files; no stashes |
| Rust source files | **1** (`main.rs`, 783 lines) |
| Rust modules | 0 (section comments only) |
| Frontend files | **1** (`index.html`, 1,475 lines, vanilla JS, no build step) |
| References to the `tauri` crate in Rust | **0** |
| `#[tauri::command]` registrations | **0** |
| `tauri_build::build()` call | **Absent** |
| `[build-dependencies]` section | **Absent** |
| Working OS drag interceptors | **0 of 3** (all stubs) |
| Conversion categories implemented | **1 of 11** (images, partial) |
| System actions implemented | **2 of 6** (Copy Path, Open in Terminal) |
| Direct dependencies | 33 declared, **8 used**, 25 unused |
| Resolved packages | 704 |
| Automated tests | **0** |
| CI configuration | **None** |
| Bundle icons | **None** |
| macOS entitlements | **None** |
| `LICENSE` file | **None** (though MIT is declared) |

### 2.3 What genuinely works

| Component | Evidence |
|---|---|
| Radial wheel geometry | `ui/index.html:885-953` — correct SVG annular sectors |
| Wheel hit-testing | `ui/index.html:1052-1078` — angle/radius selection with dead zones |
| Contextual format filtering | `ui/index.html:837-839`; `main.rs:272` |
| Mixed-selection detection | `ui/index.html:824-831`; `main.rs:208-221` |
| File category classification | `main.rs:146-172` (extension-based) |
| Non-destructive output naming | `main.rs:464-486` (with a TOCTOU caveat) |
| Atomic image write | `main.rs:508-524` (with a `persist` caveat) |
| Single & batch image conversion | `main.rs:490-527` |
| Target-size compression (binary search) | `main.rs:531-563` — real 6-iteration WebP search |
| Copy Path | `main.rs:579-589` |
| Open in Terminal | `main.rs:618-626` |

### 2.4 What is absent or stubbed

Everything else. Notably: no Tauri integration, no window, no event loop, no tray icon, no native drag interception, no drag payload acquisition, no drag destination, no IPC command registration, no progress reporting, no cancellation, no video/audio/PDF/document/archive processing, no HEIC support, no EXIF handling, no tests, no packaging.

---

## 3. Most Important Verified Findings

Ordered by consequence. All are **OBSERVED** unless marked otherwise.

| # | Finding | Evidence |
|---|---|---|
| **F-01** | **The Rust crate never references Tauri.** No `Builder`, no `generate_context!`, no `invoke_handler`, no `#[tauri::command]`. The token `tauri` does not appear in `main.rs`. | `src-tauri/src/main.rs` (exhaustive search) |
| **F-02** | **`build.rs` never calls `tauri_build::build()`.** It only prints a rerun directive. The build script's recorded output is exactly that one line. | `src-tauri/build.rs:1-3`; `target/debug/build/tangerine-rs-*/output` |
| **F-03** | **`tauri-build` is not a build dependency.** Its `Cargo.lock` entry is a transitive dependency of the `tauri` crate, not of this package. | `Cargo.toml` (no `[build-dependencies]`); `Cargo.lock:5477` vs `Cargo.lock:5312-5344` |
| **F-04** | **`main()` is a demo, not an application.** It builds one session from the fictional path `/Users/demo/Pictures/holiday.heic`, prints a line, stores it, and returns. | `main.rs:678-696` |
| **F-05** | **All three OS drag interceptors are stubs.** `start_listening` ignores its callback and returns `Ok(())`; `inspect_active_drag_files` returns an empty vector. | `main.rs:387-453` |
| **F-06** | **The four macOS crates are declared but never imported.** `core-graphics`, `objc2`, `objc2-foundation`, `objc2-app-kit` have zero code references. | `Cargo.toml:59-62` vs source search |
| **F-07** | **The IPC contract is broken in three ways.** camelCase vs snake_case; three different slice-ID prefix vocabularies; a missing `targetKb` parameter. | `ui/index.html:1106-1108` vs `main.rs:702-707,723,751,760,769,274,340,363` |
| **F-08** | **Unrecognised actions report success.** The handler's fallback returns `ok: true` with empty outputs for any unknown slice ID — converting failure into apparent success. | `main.rs:778-782` |
| **F-09** | **The offline guarantee is contradicted by the frontend.** Tailwind and Google Fonts load from remote CDNs on every launch, with no CSP to constrain them. | `ui/index.html:7-10`; `tauri.conf.json` (no `security.csp`) |
| **F-10** | **The PRD's modifier mapping conflicts with Finder.** `⌘`-drag in Finder **moves** files — directly contradicting the non-destructive guarantee. | `PRD.md:52` vs `PRD.md:207` |
| **F-11** | **HEIC cannot be handled.** The PRD's flagship example (`holiday.heic`) is not decodable by the chosen `image` crate, and no HEIC library is a dependency. | `PRD.md:177`; `image` 0.25.10 feature set; `libheif-rs` absent |
| **F-12** | **25 of 33 direct dependencies are unused.** `tokio`, `symphonia`, `lopdf`, `calamine`, `zip`, `objc2`, and 19 others have zero references. | `Cargo.toml:8-77` vs source search |
| **F-13** | **The frontend fabricates IPC log entries** describing Rayon work and file writes that never occur, while performing no filesystem operation. | `ui/index.html:513-528, 1148-1218` |
| **F-14** | **Two incompatible `objc2` majors** (0.5.3 and 0.6.5), plus duplicate `core-graphics` (0.24/0.25), are compiled together — a blocker for native work. | `Cargo.lock:3350,3360,884,897` |
| **F-15** | **Zero tests, zero CI, no LICENSE file.** | Repository-wide search |

### 3.1 A finding worth stating separately

**The build artifacts on disk tell a story.** `src-tauri/target/` is 2.9 GiB and contains successful fingerprints for ~250 third-party crates — including `tauri`, `wry`, `tao`, `tray-icon`, `muda`, and `window-vibrancy`. But there is **no binary** at `target/debug/tangerine-rs`, and **no `target/release/` at all**.

**Interpretation (INFERRED, not verified):** the dependency graph compiled successfully on this machine, but the project's own crate has no successful compilation artifact. A build was most plausibly attempted and did not complete. **This audit did not run any build and does not assert a specific error.**

The practical implication is encouraging: the native toolchain and all C dependencies demonstrably work on this ARM64 host.

---

## 4. Major Unknowns

| # | Unknown | Why it matters | How to resolve |
|---|---|---|---|
| **U-01** | **Is the Finder drag payload readable mid-drag by another process?** | The entire "zero-click" premise depends on it. The PRD asserts it; nothing verifies it. | Phase 3 spike |
| **U-02** | **Does `draggingEntered:` fire for a window shown *after* a drag began?** | Determines whether the HUD can be cursor-positioned dynamically or must be pre-placed | Phase 3 spike |
| **U-03** | **Does showing a window cancel the Finder drag?** | If yes, the feature is unusable | Phase 3 spike |
| **U-04** | **Which TCC permission is actually required, and can Input Monitoring be avoided?** | Determines the product's permission story and App Store viability | Phase 3 spike |
| **U-05** | **Can a Tauri window be non-activating, always-on-top and drag-receptive simultaneously?** | If not, a separate native module (Approach C) becomes necessary | Phase 3/4 |
| **U-06** | **What is the real HUD spawn latency through a WebView?** | The PRD's 16 ms target may be unattainable | Phase 4 instrumentation |
| **U-07** | **What are the actual idle memory and CPU figures?** | PRD targets (25–35 MB, 0.0 %) are unverified and two are likely unattainable | Phase 6 measurement |
| **U-08** | **What is FFmpeg's licensing position for this distribution?** | A GPL FFmpeg build would conflict with MIT distribution | Before Phase 5+ |

---

## 5. Top Technical Risks

Full register in A8 (48 risks). The five highest-priority:

| Rank | Risk | Likelihood | Impact | Blocking | Why it ranks here |
|---|---|---|---|---|---|
| **1** | **RISK-001/002/003 — The application cannot launch** (no Tauri integration, no `tauri_build::build()`, no build dependency) | High | Critical | **Yes** | Total blocker. But cheap to fix — four changes. |
| **2** | **RISK-004 — Finder drag payload accessibility is unverified** | Medium | Critical | **Yes** | If false, the product specification must change. Cannot be resolved by reading code. |
| **3** | **RISK-005/006 — Overlay window may not receive an in-flight drag, or may cancel it** | Medium | Critical | **Yes** | Determines whether the HUD architecture is viable at all. |
| **4** | **RISK-008 — The modifier mapping conflicts with Finder's destructive `⌘`-drag** | High | High | **Yes** | A design contradiction that must be resolved before Phase 4, and it undermines the non-destructive promise. |
| **5** | **RISK-011/012 — The offline guarantee is false** | High | High | No | A user-facing privacy claim that is currently contradicted by the code. Reputationally serious. |

**Risks 1–3 are all resolved or characterised in Phases 2–3.** That is the justification for the phase ordering.

---

## 6. Readiness for Phase 1

**The project is ready for Phase 1.**

Phase 1 requires no source changes, no architecture decisions beyond three recorded choices, and no resolution of the unknowns above. Its preconditions are satisfied:

- Repository baseline established and clean.
- Source and configuration fully inventoried.
- Requirements traced to evidence (A3, 112 rows).
- Architecture assessed (A5).
- Apple Silicon readiness assessed (A6).
- Finder feasibility risks identified (A4).
- Security and filesystem safety assessed (A7).
- Risk register complete (A8, 48 risks).

The only genuine Phase 1 obstacle is **disk space**: 6.5 GiB free against an estimated 8–14 GiB needed. This is environmental and trivially resolved.

---

## 7. Required Phase 1 Actions

| # | Action | Type | Blocker if skipped |
|---|---|---|---|
| 1 | Free ≥ 15 GiB disk (remove the git-ignored 2.9 GiB `target/`) | **Destructive to build cache** — requires user approval | Phase 2 build fails |
| 2 | Confirm `rustc` ≥ 1.77, `cargo tauri` ≥ 2.0, `xcode-select -p`, `xcrun --find clang` | Verification | Phase 2 |
| 3 | Record the **distribution channel** decision (direct `.dmg` vs Mac App Store) | Decision | Entitlements, permission strategy |
| 4 | Record the **modifier remapping** decision (avoid `⌘`/`⌥`) | Decision | Phase 4 interaction design |
| 5 | Record the **MSRV** | Decision | CI matrix |
| 6 | Add `LICENSE` (MIT) | New file | Legal completeness |
| 7 | Correct the PRD's 26-vs-32 tool count and the unverifiable "275" claim | Doc edit | Downstream work on a false spec |
| 8 | Correct the README's offline claim and build instructions | Doc edit | Propagates a false belief |
| 9 | Correct the frontend's "Tauri v2 Ready" badge and fabricated IPC log entries | UI text | Misleads developers and users |

Actions 1–6 are strictly necessary. Actions 7–9 are strongly recommended (RISK-045) but could be deferred to Phase 2.

---

## 8. Required Phase 2 Actions

| # | Action | Addresses |
|---|---|---|
| 1 | Add `[build-dependencies] tauri-build = { version = "2", features = [] }` | RISK-003 |
| 2 | Rewrite `build.rs` to call `tauri_build::build()` | RISK-002 |
| 3 | Replace the demo `main()` with `tauri::Builder` + `generate_context!` + `.run()`; preserve the demo behind a feature flag | RISK-001 |
| 4 | Create `src-tauri/icons/`; add `bundle.icon` | RISK-021 |
| 5 | Restrict `bundle.targets` to `["app","dmg"]` | RISK-021 |
| 6 | Trim 33 direct dependencies to the 8 used plus `tauri` | RISK-023 |
| 7 | Verify: `cargo check` → `cargo build` → `cargo tauri dev` → window opens | Gate |
| 8 | Verify the `radial-hud` window can be shown programmatically | Gate |
| 9 | Add 4+ unit tests (`WheelResolver::classify_path`, output naming) | RISK-036 |
| 10 | Add CI on `macos-14`; add `cargo-deny` | RISK-036, RISK-044 |
| 11 | Produce a `.app` bundle via `cargo tauri build` | Gate |

**Items 1–3 are a single atomic change set.** The app does not compile unless all three are applied together. This is the highest-leverage work in the entire plan.

---

## 9. Mandatory Phase 3 Feasibility Questions

These must be answered with executable evidence before Phase 4 designs anything. **No amount of code reading substitutes.**

| # | Question | If unfavourable |
|---|---|---|
| **Q-01** | Is `public.file-url` present on the drag pasteboard at drag start for Finder drags? | Payload must come from the drop instead; PRD §4.1 is wrong |
| **Q-02** | Can a **different process** read it during an active drag? | Approach A collapses |
| **Q-03** | Does that read **block** until drop? | HUD freezes at the worst moment |
| **Q-04** | Does `draggingEntered:` fire for a window shown **after** the drag began? | Approach B requires pre-positioning or a cursor jiggle |
| **Q-05** | Does showing a window **cancel** the drag? | Feature unusable; return to Phase 3 with a different approach |
| **Q-06** | Which TCC permission does a listen-only mouse tap require on macOS 15.6? | Determines permission story and App Store viability |
| **Q-07** | Can modifier state be read from mouse event flags, avoiding Input Monitoring? | Larger permission surface if not |
| **Q-08** | Can a Tauri window be non-activating and drag-receptive simultaneously? | Forces Approach C (separate native module) |
| **Q-09** | How do file-promise drags present? | Partial coverage; needs a fallback message |
| **Q-10** | What is the real modifier-press → painted-wheel latency? | PRD's 16 ms target may need revision |

**The Phase 3 gate has three outcomes**, not two: GO (A or B viable), CONDITIONAL GO (degraded but shippable), or NO-GO (adopt Approach D and re-scope the interaction model).

---

## 10. Command and Evidence Ledger

All commands were read-only. Execution directory was the repository root unless noted.

| Command | Purpose | Read-only? | Status | Relevant result |
|---|---|---|---|---|
| `pwd` | Confirm working directory | Yes | Executed | `/Users/wardana/Downloads/tangerine-rs` |
| `uname -m` | Confirm architecture | Yes | Executed | `arm64` |
| `sw_vers` | Confirm OS version | Yes | Executed | macOS 15.6.1, build 24G90 |
| `ls -la` | Top-level inventory | Yes | Executed | 5 entries + `.git` |
| `git rev-parse --show-toplevel` | Repository root | Yes | Executed | `/Users/wardana/Downloads/tangerine-rs` |
| `git status --short --branch` | Working tree state | Yes | Executed | `## main...origin/main`, clean |
| `git log -1 --format=...` | HEAD commit | Yes | Executed | `5e96eeb3...` |
| `git branch -a` | Branch inventory | Yes | Executed | `main`, `remotes/origin/main` |
| `git stash list` | Stash inventory | Yes | Executed | Empty |
| `git log --format='%h \| %ad \| %s'` | Commit history | Yes | Executed | 4 commits, 2026-10-23 |
| `git ls-files` | Tracked files | Yes | Executed | 11 files |
| `git ls-files -s` | File modes | Yes | Executed | Mixed 100644/100755 |
| `git remote -v` | Provenance | Yes | Executed | GitHub `wardanaa/tangerine-rs` |
| `find . -path ./.git -prune -o -type f -print` | File inventory | Yes | Executed | Dominated by `target/`; clean tree obtained by pruning |
| `wc -l` on all tracked files | Size profile | Yes | Executed | 10,060 lines total |
| `cat .gitignore`, `.taurignore` | Ignore rules | Yes | Executed | `src-tauri/target/`; 3 nonexistent paths |
| `xcode-select -p` | Toolchain | Yes | Executed | `/Library/Developer/CommandLineTools` |
| `xcrun --find clang` | Compiler | Yes | Executed | `/Library/Developer/CommandLineTools/usr/bin/clang` |
| `rustc --version` | Compiler version | Yes | Executed | 1.99.1 |
| `cargo --version` | Cargo version | Yes | Executed | 1.99.1 |
| `rustup show` | Toolchain state | Yes | Executed | `stable-aarch64-apple-darwin` active |
| `rustup target list --installed` | Targets | Yes | Executed | `aarch64-apple-darwin` |
| `cargo tauri --version` | Tauri CLI | Yes | Executed | 2.12.4 |
| `df -h .` | Disk space | Yes | Executed | 6.5 GiB available (**constraint**) |
| `sysctl -n hw.memsize hw.ncpu` | Hardware | Yes | Executed | 16 GiB, 8 cores |
| `which brew; brew --version` | Package manager | Yes | Executed | `/opt/homebrew`, 7.0.10 (ARM64 prefix) |
| `which ffmpeg ffprobe` | Media tooling | Yes | Executed | Present (unused) |
| `node --version` | Node | Yes | Executed | v22.23.4 |
| `du -sh src-tauri/target` | Build cache size | Yes | Executed | 2.9 GiB |
| `ls src-tauri/gen` | Schema dir | Yes | Executed | **Does not exist** |
| `ls src-tauri/icons` | Icon dir | Yes | Executed | **Does not exist** |
| `ls src-tauri/target/debug/tangerine-rs` | Binary | Yes | Executed | **Does not exist** |
| `ls src-tauri/target/release` | Release dir | Yes | Executed | **Does not exist** |
| `cat target/debug/build/tangerine-rs-*/output` | Build script output | Yes | Executed | Only `cargo:rerun-if-changed=tauri.conf.json` |
| `grep -c 'name = ' Cargo.lock` | Package count | Yes | Executed | 704 |
| `grep 'name = "tauri"' -A3 Cargo.lock` | Tauri version | Yes | Executed | 2.12.5 |
| `grep 'name = "tauri-build"' -A2 Cargo.lock` | tauri-build presence | Yes | Executed | 2.7.4 (transitive, not direct) |
| `grep 'name = "objc2"' -A2 Cargo.lock` | Duplicate majors | Yes | Executed | **0.5.3 and 0.6.5** |
| `grep -n "tauri" src-tauri/src/main.rs` | Tauri usage | Yes | Executed | **No matches** |
| `grep -n "#\[tauri::command\]\|generate_handler\|generate_context" main.rs` | Command registration | Yes | Executed | **No matches** |
| `grep -n "build-dependencies" Cargo.toml` | Build deps | Yes | Executed | **No matches** |
| Per-crate `grep -c` over `main.rs` (33 crates) | Dependency usage | Yes | Executed | **25 crates with 0 references** |
| `grep -rn "#\[test\]\|#\[cfg(test)\]\|mod tests"` | Test presence | Yes | Executed | **No matches** |
| `ls .github` | CI presence | Yes | Executed | **Does not exist** |
| `grep -o 'https://[^" ]*' ui/index.html` | Remote assets | Yes | Executed | **3 CDN hosts** |
| `grep -n "rename_all\|serde(" main.rs` | Serde config | Yes | Executed | **No matches** |
| `awk -F'\t' '{print NF}'` on TSVs | Column validation | Yes | Executed | Uniform 10 columns |
| Read of `tempfile-3.27.0/src/file/mod.rs:204,256` | Verify persist semantics | Yes | Executed | `persist` passes `true` (overwrite) |
| Read of `image-0.25.10/src/io/format.rs` | Verify format support | Yes | Executed | No HEIC; AVIF writable |
| Read of `webp-0.3.1/src/encoder.rs:58` | Verify encode signature | Yes | Executed | `encode(&self, quality: f32)` |
| Read of `tauri-2.12.5/Cargo.toml` features | Verify feature names | Yes | Executed | `tray-icon`, `macos-private-api` valid |
| Listing of `target/.../out/permissions/window/autogenerated/commands/` | Verify permission IDs | Yes | Executed | `set_position.toml`, `set_focus.toml`, `hide.toml` present |

### Commands NOT executed (and why)

| Command | Status | Reason |
|---|---|---|
| `cargo build` / `cargo check` / `cargo test` / `cargo tauri dev` | **NOT EXECUTED** | Prohibited by Phase 0 read-only constraint |
| `cargo install` / `brew install` | **NOT EXECUTED** | Prohibited (no installation) |
| `git commit` / `git checkout` / `git branch` | **NOT EXECUTED** | Prohibited (no history mutation) |
| Any network request | **NOT EXECUTED** | Not authorised |
| Any macOS permission request | **NOT EXECUTED** | Prohibited |
| `cargo-deny` / `cargo-audit` | **NOT EXECUTED** | Tool not installed; installing is prohibited |

### Write operations performed

Only the nine Phase 0 artifacts in `artifacts/phase-0/`. No tracked file was modified. `git status` after artifact creation will show only `artifacts/` as untracked.

---

## 11. Final GO / NO-GO Decision

```text
PHASE 0 DECISION: CONDITIONAL GO
```

### Justification

**Why not GO.** A GO would require that no unresolved issue prevents safe environment preparation, and that documented architecture maps to actual code. Two conditions fail:

1. The documented architecture does **not** map to actual code — the application has no Tauri integration and cannot launch.
2. The product's defining capability rests on an **unverified platform assumption** (RISK-004) that no static analysis can settle.

**Why not NO-GO.** The NO-GO criteria are not met:

1. Essential source files are fully accessible — all 11 tracked files were read and understood.
2. The repository can be reliably audited — it is small, clean, and internally consistent enough to analyse.
3. No critical security or provenance concern prevents continuation — no secrets, no copied assets, no decompiled code. The IP posture is clean.
4. The next phase is well-defined — Phase 1 and Phase 2 are concrete, small, and low-risk.
5. No unresolved blocker prevents provisioning — the only Phase 1 obstacle is disk space, which is environmental.

**Why CONDITIONAL GO.** The project can safely proceed to environment preparation, and the remaining uncertainties have explicit validation plans. Three conditions must be met before later phases:

### Conditions

**C-1 — Phase 1 (mandatory before Phase 2):**
- ≥ 15 GiB free disk space.
- Toolchain confirmed (`rustc` ≥ 1.77, `cargo tauri` ≥ 2.0, CLT, clang).
- Distribution channel, modifier remapping, and MSRV decisions recorded.

**C-2 — Phase 2 (mandatory before Phase 3):**
- `cargo tauri dev` opens a window reproducibly.
- The `radial-hud` window can be shown programmatically.
- At least 4 unit tests pass.
- The original demo `main()` preserved behind a feature flag.

**C-3 — Phase 3 (mandatory before Phase 4):**
- The drag-pasteboard question (Q-01/Q-02/Q-03) answered with executable evidence.
- The `draggingEntered:`-on-in-flight-drag question (Q-04) answered.
- The drag-cancellation question (Q-05) answered.
- The required TCC permission identified.
- Approach D demonstrated as a working fallback.
- **If Approach A and B both fail, the product specification must be revised before Phase 4 proceeds.**

**Additional standing condition:** no user-facing claim of offline operation, zero-click interaction, or format support may be made until it is demonstrated. The current claims are false.

---

## 12. Next-Phase Handoff Brief

### Files to read first (in this order)

1. `artifacts/phase-0/PHASE-0-EXECUTION-SUMMARY-AND-HANDOFF.md` — this document.
2. `artifacts/phase-0/PHASE-0-REPOSITORY-INVENTORY.md` — what actually exists.
3. `artifacts/phase-0/PHASE-0-APPLE-SILICON-BUILD-READINESS.md` §3.1 — the four-item change set.
4. `artifacts/phase-0/PHASE-0-MACOS-FEASIBILITY-ASSESSMENT.md` §9 — the Phase 3 test matrix.
5. `src-tauri/src/main.rs` — the entire backend, in one sitting.
6. `src-tauri/Cargo.toml`, `build.rs`, `tauri.conf.json` — the configuration that must change.

### Constraints to preserve

| Constraint | Reason |
|---|---|
| Do not treat `PRD.md` as evidence of implementation | It describes intent; the code does not implement it |
| Do not treat `README.md` build instructions as working | They are aspirational |
| Do not trust the frontend's IPC log panel | It fabricates entries |
| Do not add Windows/Linux code | macOS must be proven first |
| Do not commit to Approach A before Phase 3 | The assumption is unverified |
| Do not report PRD performance targets as met | None have been measured |
| Do not enable `local-ai-redact` | `ort-sys` provenance unreviewed |
| Preserve the existing demo `main()` behind a feature flag | It is the only runnable demonstration of the resolver and engine |

### Top tasks for the next session

**Phase 1 (in order):**
1. Request user approval to remove `src-tauri/target/` (2.9 GiB, git-ignored).
2. Verify toolchain: `rustc`, `cargo tauri`, `xcode-select -p`, `xcrun --find clang`.
3. Record three decisions: distribution channel, modifier remapping, MSRV.
4. Add `LICENSE`.
5. Correct the PRD, README, and frontend status claims.

**Phase 2 (only after Phase 1 gate):**
6. Add `[build-dependencies] tauri-build`.
7. Rewrite `build.rs` to call `tauri_build::build()`.
8. Replace `main()` with a minimal `tauri::Builder`.
9. `cargo check` → `cargo build` → `cargo tauri dev` → confirm a window opens.

**Items 6–8 are one atomic change set.** Apply them together.

### Acceptance criteria for the next session

- [ ] `df -h .` shows ≥ 15 GiB free.
- [ ] Toolchain verified and recorded.
- [ ] Three decisions recorded in `artifacts/phase-1/DECISIONS.md`.
- [ ] `LICENSE` present and matching the manifest.
- [ ] Documentation corrections applied.
- [ ] `cargo check` exits 0.
- [ ] `cargo tauri dev` opens a window that loads `ui/index.html`.
- [ ] The `radial-hud` window can be shown programmatically.
- [ ] `git status` shows only intended changes.

### Known technical risks to carry forward

| Risk | Note for next session |
|---|---|
| RISK-001/002/003 | Cheap to fix; must be fixed together |
| RISK-004 | **Do not architect around the PRD's pasteboard claim until Phase 3 proves it** |
| RISK-005/006 | Overlay behaviour under an in-flight drag is unknown |
| RISK-008 | The `⌘` mapping must be decided before Phase 4 |
| RISK-011/012 | The offline claim is currently false — do not repeat it |
| RISK-020 | Disk space will stop the build |
| RISK-022 | `objc2` duplication will obstruct native code |
| RISK-025 | FFmpeg licensing must be resolved before video work |

### Explicitly deferred work

- All native drag interception implementation (Phase 3 is a spike, not product code).
- All conversion work beyond images.
- All multi-window UI architecture.
- Windows and Linux entirely.
- On-device AI, background removal, photo editing.
- Packaging, signing, notarisation.
- Wayland support — requires its own feasibility study and likely a re-scoped UX.

---

## 13. Phase 0 Success Criteria — Verification

| Criterion | Status | Evidence |
|---|---|---|
| Repository baseline recorded | ✅ | A1 §2 |
| Source files and configuration inventoried | ✅ | A1 §4–§7 |
| PRD requirements traced to implementation evidence | ✅ | A3 (112 requirements) |
| Rust/Tauri architecture assessed | ✅ | A5 |
| Apple Silicon readiness assessed | ✅ | A6 |
| Finder mid-drag feasibility risks explicitly identified | ✅ | A4 §3, §10; A8 RISK-004–007 |
| Filesystem and offline security requirements assessed | ✅ | A7 |
| Technical risk register complete | ✅ | A8 (48 risks) |
| Phase 1 and Phase 2 execution plans actionable | ✅ | A9 §2–§3 |
| Phase 3 proof-of-concept criteria defined | ✅ | A4 §9; A9 §4 |
| All required artifacts created | ✅ | 9 files in `artifacts/phase-0/` |
| Final GO/NO-GO recommendation issued | ✅ | §11 — CONDITIONAL GO |
| No prohibited source-code or system changes made | ✅ | Only `artifacts/` written; `git status` clean for tracked files |

---

## 14. Closing Assessment

The most useful thing this audit can say is this: **the repository is in better shape than its documentation suggests, and worse shape than its interface suggests.**

The documentation claims a working cross-platform application. It is not that. But the underlying design instincts are sound — the domain model is well-chosen, the resolver implements real contextual logic, the conversion engine has a correct non-destructive architecture, and the configuration files are genuinely v2-shaped rather than leftover v1. Whoever wrote this understood the problem.

The interface suggests a finished product. It is not that either. It is a carefully constructed demonstration that runs on synthetic data and logs work it never performs.

What sits between those two impressions is a modest amount of connective code and one genuinely hard research question. The connective code is Phase 2 — four changes, well understood. The research question is Phase 3 — and it may tell us the product needs to be something other than what the PRD describes.

That is why the recommendation is CONDITIONAL GO rather than GO. Not because the project is in trouble, but because it would be irresponsible to commit architecture to an assumption that has never been tested, in a repository whose documentation has already proven willing to describe things that do not exist.

Proceed to Phase 1. Free the disk. Record the decisions. Fix the claims. Then make it launch — and then, before building anything on top of it, find out whether the drag payload is actually reachable.

---

*End of Artifact 10. End of Phase 0.*
