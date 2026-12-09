# PHASE 0 — Artifact 5: Rust and Tauri Architecture Audit

**Project:** Tangerine-RS
**Artifact ID:** A5
**Audit mode:** Read-only
**Audit date:** 2026-10-23
**Scope:** `src-tauri/Cargo.toml`, `Cargo.lock`, `build.rs`, `src/main.rs`, `tauri.conf.json`, `capabilities/default.json`, `ui/index.html`

---

## 1. Rust Module Assessment

### 1.1 Actual structure

`src-tauri/src/` contains **one file**: `main.rs`, 783 lines.

There is:
- No `lib.rs`
- No `mod` declaration anywhere in the file
- No submodule directory
- No `[lib]` target in `Cargo.toml`
- No `[[bin]]` target (the default binary target is inferred from `src/main.rs`)

The file is organised by **section comments**, not by Rust modules:

```
// 1. DOMAIN MODELS                        (lines 23-136)
// 2. CONTEXTUAL WHEEL RESOLVER            (lines 138-370)
// 3. CROSS-PLATFORM MID-DRAG INTERCEPTOR  (lines 372-453)
// 4. NON-DESTRUCTIVE CONVERSION ENGINE    (lines 455-564)
// 5. CROSS-PLATFORM SYSTEM ACTIONS        (lines 566-658)
// 6. APPLICATION ENTRYPOINT & HUD         (lines 660-696)
// 7. TAURI V2 IPC COMMAND HANDLERS        (lines 698-783)
```

**Assessment:** this is a manageable prototype shape for a *sketch*, and it is not yet a liability in raw line count (783 lines is modest). But it is structurally incompatible with the PRD's requirements, for concrete reasons:

1. **Platform-specific code cannot be isolated.** The three interceptors are `#[cfg]`-gated structs in a shared file. As soon as real `CGEventTap`, `objc2`, and COM code lands, `main.rs` becomes an unmaintainable mix of three platforms' internals.
2. **Nothing is unit-testable.** No module boundaries means no `#[cfg(test)]` isolation, no ability to test `WheelResolver` without pulling in the whole binary.
3. **`main.rs` cannot be a library.** A binary-only crate cannot expose internals to integration tests in `tests/`.
4. **The PRD's own architecture (§4.1) calls for a `trait OsDragInterceptor` abstraction layer** — which exists as a trait but has no module to live in.

### 1.2 Separation-of-concerns assessment

The PRD implicitly requires nine separable concerns. The current state:

| Concern | PRD source | Current location | Separated? |
|---|---|---|---|
| 1. Application lifecycle | §4.2 | `main()` lines 678-696 | No — mixed with demo code |
| 2. OS-specific integration | §4.1 | lines 372-453 (cfg-gated) | **Trait exists; no module** |
| 3. Drag detection | §4.1 | lines 387-453 (stubs) | No |
| 4. File inspection | §3.2 | lines 146-172 | Functionally inline in resolver |
| 5. Action selection | §2.2 | lines 176-369 | **Yes — `WheelResolver`** |
| 6. Conversion engine | §4.3 | lines 459-564 | **Yes — `ConversionEngine`** |
| 7. Job scheduling | §4.3 | **Absent** | No |
| 8. Filesystem output | §6 | lines 464-527 | Partly in engine |
| 9. UI communication | §4.2 | lines 717-783 | **Yes, but dead code** |

**Score: 3 of 9 concerns are genuinely separated.** The best-separated ones (`WheelResolver`, `ConversionEngine`) are also the ones with real implementations — a good sign that the author's instincts were correct where they applied them.

### 1.3 Type design assessment

The domain model is the strongest part of the backend.

| Type | Design quality | Notes |
|---|---|---|
| `WheelMode` | Good | 3 variants, `Copy`, serialisable — correct for a value type |
| `FileCategory` | Good | 12 variants including `Directory` and `Unknown`; `Hash` derived for set use |
| `WheelSlice` | Adequate | `id`, `label`, `icon_name`, `action_payload` — reasonable |
| `SliceAction` | Good | Tagged enum with payloads; idiomatic |
| `FileTool` | Good but oversized | 33 variants in one flat enum; see §1.4 |
| `SystemAction` | Good | Exactly 6, matching PRD §3.4 |
| `ActiveDragSession` | Adequate | Serialisable snapshot; reasonable shape |
| `AppState` | Weak | `Mutex<Option<ActiveDragSession>>` with no lifecycle; no `RwLock`; no channels |

### 1.4 `FileTool` enum analysis

33 variants:

- Image: 11 (`CompressImage` … `ReadQrCode`)
- Video: 10
- Audio: 7
- PDF/Archive: 5

**Observation (OBSERVED):** the enum contains 33 variants while `PRD.md:33,72` says "26 alat" and the PRD's own enumeration totals 32 items. The discrepancy arises because the PRD merges "Remove Background & Read QR Code" into a single item (PRD line 86) while the code splits them into `RemoveBackground` and `ReadQrCode`. The code is arguably more correct; the PRD is internally inconsistent (see A2 §8.1, DOC-1).

**Design criticism:** a flat 33-variant enum conflates *categories* (image/video/audio/pdf) with *tools*. Every `match` must either handle all 33 or use a wildcard, and there is no type-level guarantee that, e.g., `TrimVideo` is only offered for video. A nested design (`FileTool::Video(VideoTool::Trim)`) would make invalid states unrepresentable. This is a genuine but non-urgent improvement.

### 1.5 Concurrency and state management

| Aspect | Current state | Assessment |
|---|---|---|
| Shared state | `Arc<AppState>` with two `Mutex` fields | Adequate for a prototype |
| Async runtime | `tokio` declared, **never used** | Declared but dead |
| Parallelism | `rayon::par_iter` in `convert_batch_images` | Real and correct |
| Channels | `crossbeam-channel` declared, **never used** | Dead |
| Cancellation | **None** — no cancellation token, no `AbortHandle` | **Absent**; PRD §6 requires cancellation-safe writes |
| Mutex poisoning | `.lock().unwrap()` at lines 591, 694, 428 | Panics on poisoning; should be handled |
| Blocking I/O in parallel context | `rayon` over `image::open` — CPU-bound, correct fit | Appropriate |
| Progress reporting | None | Absent |

**Critical gap:** the PRD requires cancellation (`PRD.md:208`: "jika pengguna membatalkan proses di tengah jalan" — if the user cancels mid-process). There is **no cancellation mechanism of any kind**. `rayon::par_iter` has no cancellation; a long batch cannot be stopped. The declared `tokio` and `crossbeam-channel` crates were presumably intended for this and were never wired up.

### 1.6 Error handling patterns

| Pattern | Usage | Assessment |
|---|---|---|
| `anyhow::Result` | Pervasive | Appropriate for an application binary |
| `.context()` / `.with_context()` | Used consistently on I/O and conversion | **Good practice** — messages are descriptive and localised |
| `thiserror` | Declared, **unused** | Dead dependency; no custom error types |
| `.unwrap()` | 4 occurrences: mutex locks (428, 591, 694) and `categories.into_iter().next().unwrap_or(...)` (223) | Mutex unwraps can panic; the last is safe |
| Panic surface | `webp::Encoder::encode` calls `.unwrap()` internally (verified in `webp-0.3.1/src/encoder.rs:59`) | An encoder failure would **panic the worker thread**, which in `rayon` aborts the batch |

**Assessment:** error handling is better than typical prototype quality — the `context()` messages are genuinely informative. The two real concerns are mutex unwraps and the panicking `webp` encode path, neither of which is currently reachable from a UI but both of which will matter once real jobs run.

### 1.7 FFI boundaries

**There are none.** No `extern "C"`, no `unsafe`, no `#[link]`, no `objc2` message sends. The `core-graphics` and `objc2*` crates are declared but never imported, so not even their safe wrappers are used.

This means the entire native-integration risk surface is **ahead of the project, not behind it**. Nothing has been proven; nothing has been attempted.

### 1.8 Verdict on the Rust backend

**A well-intentioned skeleton with three genuinely good pieces (`WheelResolver`, `ConversionEngine`, the domain types) surrounded by stubs, dead dependencies, and no Tauri integration.**

The code reads as though written by someone who understood the design but stopped before the hard parts. The hard parts — Tauri lifecycle, native drag interception, windowing — are precisely what is missing.

---

## 2. Dependency Assessment

### 2.1 Manifest overview

| Field | Value |
|---|---|
| Package name | `tangerine-rs` |
| Version | `0.1.0` |
| Edition | `2021` |
| License | `MIT` (declared; no `LICENSE` file exists) |
| `rust-version` (MSRV) | **Not declared** |
| Direct dependencies | 33 (+ 3 platform blocks) |
| `[build-dependencies]` | **Absent** |
| Features | `default = []`, `local-ai-redact = ["dep:ort"]` |
| Resolved packages | 704 |

### 2.2 Version constraint analysis

| Crate | Declared | Resolved | Semver-compatible? | Note |
|---|---|---|---|---|
| `tauri` | `"2.1"` | 2.12.5 | Yes (caret) | Wide drift from declared minimum |
| `tokio` | `"1.41"` | (in lock) | Yes | Unused |
| `image` | `"0.25"` | 0.25.10 | Yes | Used |
| `webp` | `"0.3"` | 0.3.1 | Yes | Used |
| `ort` | `"2.0.0-rc.8"` | 2.0.0-rc.15 | Pre-release; rc.8 → rc.15 is **not** semver-stable | Optional, unused, locked anyway |
| `printpdf` | `"0.7"` | 0.7.0 | Yes | Unused |

**Concern:** `ort = "2.0.0-rc.8"` is a release-candidate pin. Pre-release versions make no semver compatibility guarantees, and the resolver has already moved it from rc.8 to rc.15. If the `local-ai-redact` feature is ever enabled, this could break without warning. `ort-sys` in particular may download prebuilt binaries at build time — a supply-chain and reproducibility concern that must be reviewed before that feature is used.

### 2.3 Dependency duplication (OBSERVED)

| Crate | Versions in lock | Cause |
|---|---|---|
| `objc2` | **0.5.3 and 0.6.5** | Project pins 0.5; Tauri 2.12 requires 0.6 |
| `objc2-app-kit` | **0.2.2 and 0.3.2** | Same |
| `objc2-foundation` | **0.2.2 and 0.3.2** | Same |
| `core-graphics` | **0.24.0 and 0.25.0** | Same |
| `thiserror` | 1.x and 2.x | Project pins 1; Tauri uses 2 |
| `lopdf` | 0.34.0 and (transitive) | See lock |

**Consequence:** two incompatible majors of the same Objective-C binding crates are compiled into one binary. If native AppKit code is later written against `objc2` 0.5 types and passed to a Tauri API expecting `objc2` 0.6 types, it will **not compile** — the types are distinct.

**Recommendation:** before writing native macOS code, align the project's `objc2*` and `core-graphics` pins with whatever Tauri 2.12 resolves (0.6.x / 0.25.x), or use only the Tauri-re-exported types. This is a Phase 3 blocker for native work, and is cheap to fix now and expensive to fix later.

### 2.4 Native-code dependencies

| Crate | Language | Build mechanism | ARM64 risk |
|---|---|---|---|
| `libwebp-sys` 0.9.6 | C (vendored) | `cc` compiles bundled libwebp | Low — builds from source with local clang |
| `zstd-sys` 2.1.2 | C (vendored) | `cc` | Low |
| `bzip2-sys` 0.1.13 | C (vendored) | `cc` | Low |
| `lzma-sys` 0.1.20 | C (vendored) | `cc` | Low |
| `objc2-*` | Rust bindings | Pure Rust + framework linkage | Low |
| `ort-sys` | Prebuilt or source | May download binaries | **Medium** — if enabled |

**No x86_64-only binary blobs were identified.** All C dependencies vendor their sources. The observed build tree contains successful fingerprints for all of these crates (e.g. `libwebp-sys-1756c9201a900807/out`, `zstd-sys-.../out`, `bzip2-sys-.../out`), which is **evidence that they compiled successfully on this ARM64 host at some point** — though the audit did not re-run them.

### 2.5 Unused-dependency problem

**25 of 33 direct dependencies have zero code references.** Full table in A1 §7.

Impact:
- **Build time:** every dependency must be compiled even if unused. `tauri` alone pulls ~500 transitive packages.
- **Binary size:** unused crates are generally eliminated by the linker, but proc-macro and build-script costs are paid regardless.
- **Audit surface:** 704 packages for a project that uses 8 crates directly.
- **False signals:** a reader of `Cargo.toml` would conclude the project supports video, audio, PDF, and archives. It does not.
- **Maintenance:** 25 dependencies to keep updated for zero benefit.

**Recommendation:** trim to the 8 used crates plus `tauri`, and reintroduce others as features are actually implemented. This is a Phase 2 action and materially de-risks the first build.

---

## 3. Tauri v2 Configuration Assessment

### 3.1 The central finding

**The Tauri framework is declared as a dependency but is not integrated in any way.**

Verified by exhaustive search: the token `tauri` does not appear anywhere in `src-tauri/src/main.rs`. There is:

- No `tauri::Builder`
- No `tauri::generate_context!`
- No `tauri::generate_handler!`
- No `.invoke_handler(...)`
- No `.run(...)`
- No `#[tauri::command]` attribute
- No `tauri::Manager` usage
- No window creation or lookup
- No event emission

**Therefore:** the application, if built, would be a console program that prints one line and exits. `tauri.conf.json` would never be read. The declared windows would never be created.

### 3.2 `build.rs` assessment

Current content (all 3 lines):

```rust
fn main() {
    println!("cargo:rerun-if-changed=tauri.conf.json");
}
```

**Required for a Tauri v2 application:**

```rust
fn main() {
    tauri_build::build();
}
```

What `tauri_build::build()` does, and what is therefore missing:

| Function | Consequence of omission |
|---|---|
| Validates `tauri.conf.json` against the v2 schema | Config errors go undetected until runtime |
| Generates `src-tauri/gen/schemas/desktop-schema.json` | `capabilities/default.json`'s `$schema` reference dangles (verified: `src-tauri/gen/` does not exist) |
| Generates ACL/permission metadata from capabilities | Capabilities are never validated or applied |
| Emits platform-specific linker flags for macOS frameworks | Framework linkage may be incomplete |
| Sets up resource/bundle wiring | Bundling has no manifest to work from |
| Generates `OUT_DIR` context consumed by `generate_context!` | `generate_context!` would fail to compile |

**The build script is not merely incomplete — it is the reason the project cannot be a Tauri app.** Every downstream Tauri capability depends on this call.

Corroborating evidence: `target/debug/build/tangerine-rs-*/output` contains exactly one line — `cargo:rerun-if-changed=tauri.conf.json` — confirming the build script ran and produced nothing else.

### 3.3 `[build-dependencies]` absence

`Cargo.toml` has no `[build-dependencies]` section, so `tauri-build` is not available to `build.rs`.

**Important clarification (OBSERVED):** `tauri-build` *does* appear in `Cargo.lock` at line 5477 (version 2.7.4). This is **not** evidence that the project depends on it. Inspection of `Cargo.lock:5426-5470` shows `tauri-build` listed in the **`tauri` crate's** dependency array. The local `tangerine-rs` package's own dependency array (`Cargo.lock:5312-5344`) contains no `tauri-build`.

A reader skimming the lockfile could easily conclude the build dependency is present. It is not.

### 3.4 `tauri.conf.json` assessment

| Key | Value | v2-correct? | Issue |
|---|---|---|---|
| `$schema` | `https://schema.tauri.app/config/2` | Yes | Correct v2 schema URL |
| `productName` | `"Tangerine-RS"` | Yes | — |
| `version` | `"0.1.0"` | Yes | Matches `Cargo.toml` |
| `identifier` | `"com.tangeriners.converter"` | Yes | Plausible reverse-DNS |
| `build.frontendDist` | `"../ui"` | **Yes for v2** | v1 used `distDir`; v2 uses `frontendDist`. Correctly migrated. |
| `build.devUrl` | absent | Acceptable | Optional |
| `build.beforeDevCommand` | absent | Acceptable | Optional; fine for a static frontend |
| `app.macOSPrivateApi` | `true` | Yes | Required for transparency; correctly set |
| `app.withGlobalTauri` | `true` | Yes | Enables `window.__TAURI__`; matches frontend usage |
| `app.windows[0]` | `main`, 1180×760, resizable | Valid but **contradicts PRD §2.1** | PRD says "no conventional main window" |
| `app.windows[1]` | `radial-hud`, 420×420, transparent, alwaysOnTop, skipTaskbar, visible:false | Valid v2 keys | Correctly specified, never instantiated |
| `app.security.csp` | **absent** | Allowed but inadvisable | No CSP with remote CDN scripts |
| `bundle.active` | `true` | Yes | — |
| `bundle.targets` | `["dmg","app","msi","nsis","deb","appimage"]` | Syntactically valid | **4 of 6 unbuildable on macOS** |
| `bundle.icon` | **absent** | **Required for bundling** | No icons exist in the repo |

**v1-vs-v2 verdict:** the configuration is **genuinely v2-shaped**, not leftover v1. `frontendDist` (not `distDir`), `app.windows` (not `tauri.windows`), `$schema` pointing at `/config/2`, and `app.macOSPrivateApi` are all correct v2 forms. This is a point in the repository's favour: whoever wrote it knew v2.

**The problem is not that the config is wrong — it is that the config is never used.**

### 3.5 `capabilities/default.json` assessment

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Default local offline permissions for Tangerine-RS",
  "windows": ["main", "radial-hud"],
  "permissions": [
    "core:default",
    "core:event:default",
    "core:window:default",
    "core:window:allow-show",
    "core:window:allow-hide",
    "core:window:allow-set-position",
    "core:window:allow-set-focus"
  ]
}
```

| Aspect | Assessment |
|---|---|
| Structure | Correct v2 capability shape |
| `windows` scoping | Correctly lists both declared windows |
| Permission identifiers | Verified against generated permission metadata: `core:window:allow-show`, `allow-hide`, `allow-set-position`, `allow-set-focus` all correspond to real commands (`hide.toml`, `set_position.toml`, `set_focus.toml` exist in the generated command set) |
| `$schema` | **Dangling** — `../gen/schemas/desktop-schema.json` does not exist because `tauri_build::build()` never runs |
| Missing permissions for intended function | No `core:webview`, no drag-drop permission, no `core:menu`/`core:tray` (needed for a menu-bar app), no `core:app` (needed for activation policy) |
| Redundant entries | `core:window:default` already includes some of the individually listed permissions |
| Security posture | Reasonable *as far as it goes* — but see §3.6 |

**Verified against generated metadata:** the local build tree contains `tauri-b6de370f4016116e/out/permissions/window/autogenerated/commands/` with `set_position.toml`, `set_focus.toml`, `hide.toml`, etc. The declared permission strings are therefore valid identifiers for this Tauri version. This is one of the few places where the repository is internally consistent.

### 3.6 The "offline" claim examined

`README.md:17` describes this file as providing "Hak akses window & event lokal (0% izin jaringan keluar)" — window and local event permissions, zero outbound-network permission.

**This is a category error, and it matters.**

A Tauri capability file governs **which IPC commands the webview may invoke**. It is a frontend-to-backend authorisation list. It says nothing about:

- Whether the Rust backend can open a TCP socket (it can — Rust `std::net` is always available).
- Whether a spawned subprocess can reach the network (it can).
- Whether the `tauri` crate's own dependencies make network calls (`reqwest` is in the dependency tree).
- Whether the *webview* can load remote resources (it can — and does: `ui/index.html:7-10` loads Tailwind and Google Fonts from CDNs).

**So the offline guarantee is:**
- **Not enforced** by the capability file.
- **Actively contradicted** by the frontend's remote CDN dependencies.
- **Unachievable** by capability configuration alone.

Genuine offline enforcement would require: vendored frontend assets, a restrictive CSP, no network-capable dependencies in the tree (or a runtime sandbox), and — for defence in depth — an App Sandbox entitlement without `com.apple.security.network.client`. None of these exist.

### 3.7 Missing Tauri integration elements

| Element | Status | Needed for |
|---|---|---|
| `tauri_build::build()` | Absent | Everything |
| `[build-dependencies] tauri-build` | Absent | Everything |
| `tauri::Builder` + `generate_context!` | Absent | Launch |
| `#[tauri::command]` registration | Absent | IPC |
| `bundle.icon` + icon assets | Absent | Bundling |
| Tray icon construction | Absent | Menu-bar residency (PRD §2.1) |
| Accessory activation policy | Absent | No-Dock-icon behaviour (PRD §2.1) |
| Window lookup by label (`get_webview_window`) | Absent | HUD control |
| Event emission (`app.emit`) | Absent | `drag-session-update` |
| Drag-drop event handling | Absent | Payload acquisition |
| macOS entitlements | Absent | Distribution, sandboxing |
| `Info.plist` usage descriptions | Absent | Accessibility/Input Monitoring prompts |
| Single-instance handling | Absent | Menu-bar app hygiene |
| Auto-launch at login | Absent | PRD's "silent background" model |

---

## 4. Frontend Integration

### 4.1 Frontend form

| Attribute | Value |
|---|---|
| Files | 1 (`ui/index.html`, 1,475 lines) |
| Framework | None — vanilla JS in an IIFE |
| Build step | None |
| Bundler config | None |
| `package.json` | **Does not exist** |
| `node_modules` | Does not exist |
| Assets | No images, no fonts, no local CSS files |

### 4.2 `frontendDist` path validation

`tauri.conf.json:7` sets `"frontendDist": "../ui"`.

Resolution: `src-tauri/` + `../ui` = `<repo>/ui`. That directory exists and contains `index.html`.

**The path is correct.** This is worth stating explicitly because it is a common failure mode and it is *not* a problem here.

### 4.3 The multi-window problem

The config declares two windows (`main`, `radial-hud`), but the frontend has **no concept of window identity**.

- No `getCurrentWindow()` call
- No window-label branching
- No separate HTML per window
- Both windows would load the **same** `ui/index.html`, rendering the entire demo UI (file grid, shelf, logs, modals) inside a 420×420 transparent HUD

**Consequence:** as configured, the `radial-hud` window would display the whole application UI squeezed into 420×420, not a radial wheel. The frontend and the window configuration describe different applications.

This must be resolved by either:
- (a) separate HTML entry points per window, or
- (b) a single entry point that branches on `getCurrentWindow().label`, or
- (c) a router driven by a query parameter or window label.

Option (b) is the least invasive and preserves the single-file frontend.

### 4.4 Tauri API usage in the frontend

```javascript
// ui/index.html:531-538
function invokeRustBackend(commandName, payload) {
  if (window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === 'function') {
    appendLog('TAURI IPC', 'invoke("' + commandName + '") dikirim ke Rust', 'info');
    return window.__TAURI__.core.invoke(commandName, payload);
  }
  appendLog('RUST ENGINE', commandName + ' → ' + JSON.stringify(payload), 'info');
  return Promise.resolve({ ok: true });
}
```

| Aspect | Assessment |
|---|---|
| API form | `window.__TAURI__.core.invoke` — **correct for Tauri v2 with `withGlobalTauri: true`** |
| Graceful degradation | Returns a fake success when Tauri is absent | 
| **The degradation is dangerous** | In a browser it fabricates `{ok: true}`; a developer could believe IPC works when it does not |
| Event listener | `window.__TAURI__.event.listen('drag-session-update', ...)` — correct v2 form |
| Listener cleanup | **None** — `listen` returns a promise of an unlisten function, which is discarded (line 542) |
| Error handling | No `.catch()` on `invoke`; a rejected promise is silently unhandled |

### 4.5 IPC contract mismatch (OBSERVED — blocking)

Three independent mismatches exist between frontend and backend:

**Mismatch 1 — field naming.** The frontend sends `{ sliceId, files }` (camelCase). The Rust struct is:

```rust
pub struct ExecuteSliceRequest {
    pub slice_id: String,
    pub files: Vec<String>,
    pub target_kb: Option<usize>,
}
```

There is **no `#[serde(rename_all = "camelCase")]`** on the struct (verified: no `serde(` attributes exist anywhere in `main.rs`). Tauri deserialises command arguments from JSON; `sliceId` would not map to `slice_id`. **This invocation would fail.**

**Mismatch 2 — slice ID prefixes.**

| Producer | Format | Example |
|---|---|---|
| Rust `WheelResolver` (`main.rs:274,340,363`) | `convert_`, `tool_`, `action_` | `convert_jpg`, `action_CopyPathToClipboard` |
| Frontend (`ui/index.html:814-867`) | `conv_`, `tool_`, `act_` | `conv_jpg`, `act_path` |
| Rust handler (`main.rs:723,751,760,769`) | matches **frontend** | `strip_prefix("conv_")`, `== "act_path"` |

The handler agrees with the frontend but **not** with the Rust generator. If the backend generator ever drives the UI, every conversion slice would miss the `conv_` prefix test.

**Mismatch 3 — missing parameter.** `compress_image_to_exact_size` needs a target size; `req.target_kb` defaults to `250` (`main.rs:738`). The frontend never sends `targetKb` (only `sliceId` and `files`), so the micro-editor's slider value is discarded and compression always targets 250 KB.

### 4.6 The silent-success fallback (OBSERVED — serious)

`main.rs:778-782`:

```rust
Ok(ExecuteSliceResponse {
    ok: true,
    outputs: vec![],
    message: format!("Aksi {} berhasil dijalankan.", req.slice_id),
})
```

Any unrecognised slice ID reports `ok: true` with an empty output list. Combined with mismatches 1–3, the realistic outcome of wiring this up naively is: **the UI reports success, no file is produced, and no error is surfaced.** This is the most damaging single defect in the IPC layer because it converts failures into apparent successes.

### 4.7 Frontend runtime dependencies

| Dependency | Type | Offline-safe? |
|---|---|---|
| `https://cdn.tailwindcss.com/3.4.17` | Remote JS | **No** — the entire styling system |
| `https://fonts.googleapis.com` | Remote CSS | **No** |
| `https://fonts.gstatic.com` | Remote font files | **No** |

Without network access, the application renders as unstyled HTML with fallback fonts. Every Tailwind utility class in the file (there are hundreds) would be inert. **The application is not offline-capable in its current form**, which directly contradicts PRD §6 and `ui/index.html:391` ("100% Offline").

---

## 5. Lifecycle Management

| Lifecycle concern | Status | Evidence |
|---|---|---|
| Process startup | Prints one line, returns | `main.rs:678-696` |
| Window creation | None | No window API calls |
| Event loop | None | No `.run()` |
| Tray/menu-bar presence | None | No tray code |
| Activation policy | None | No AppKit calls |
| Run-at-login | None | No `SMAppService` / `LSSharedFileList` |
| Graceful shutdown | N/A — exits immediately | — |
| Single-instance enforcement | None | — |
| State persistence | None — `AppState` is in-memory, discarded on exit | `main.rs:664-676` |
| Crash recovery | None | — |

**Assessment:** there is no lifecycle to assess. The program has a `main()` that terminates.

For the product to work, the following lifecycle must be established, and none of it exists:

```text
Launch (no Dock icon, accessory policy)
  → create tray icon
  → pre-create hidden HUD window
  → install native event monitor
  → enter event loop
       ├─ modifier+drag detected → position & show HUD
       ├─ drag-enter → read payload, render slices
       ├─ drop → dispatch action → show progress
       ├─ drag cancelled → hide HUD
       └─ tray menu → settings / quit
  → clean shutdown
```

---

## 6. IPC Integration

### 6.1 Current state

```text
Frontend                          Backend
─────────────────────────────────────────────────────────────
invoke('execute_slice_action',    [NOTHING REGISTERED]
       {sliceId, files})
        │
        └──→ silently falls back to fake {ok:true}
             when window.__TAURI__ is absent

event.listen('drag-session-update')  [NOTHING EMITS]
        └──→ never fires
```

**Both directions of the IPC contract are unimplemented.** The frontend is written against an API that does not exist; the backend has a handler function that nothing calls.

### 6.2 What must exist

| Direction | Mechanism | Current | Required |
|---|---|---|---|
| Frontend → Backend | `invoke('execute_slice_action', ...)` | No command registered | `#[tauri::command]` + `.invoke_handler(generate_handler![...])` |
| Frontend → Backend | Field naming | camelCase vs snake_case | `#[serde(rename_all = "camelCase")]` on request struct |
| Backend → Frontend | `emit("drag-session-update", session)` | Nothing emits | `AppHandle::emit` from the drag monitor |
| Frontend → Backend | Slice ID vocabulary | Three inconsistent vocabularies | Single shared constant set |
| Backend → Frontend | Progress events | None | `emit("conversion-progress", ...)` |
| Frontend → Backend | Cancellation | None | `invoke('cancel_job', {jobId})` |
| Frontend → Backend | Settings persistence | In-memory only | Commands + disk store |

### 6.3 Cross-thread constraint

Tauri commands run on a thread pool by default. Native event monitors must run on a thread with a CFRunLoop. Emitting events from the monitor thread to the webview requires the `AppHandle`, which is `Send + Sync` and safe to clone across threads. This is workable, but the architecture must be explicit: the event monitor owns its own thread and run loop; it communicates via `AppHandle::emit` and a channel for anything that must not block.

The currently-declared `crossbeam-channel` dependency is presumably for exactly this, and is unused.

---

## 7. Platform-Specific Abstractions

### 7.1 The existing trait

```rust
pub trait OsDragInterceptor: Send + Sync {
    fn start_listening(&self, on_trigger: Arc<dyn Fn(i32, i32, WheelMode, Vec<PathBuf>) + Send + Sync>) -> Result<()>;
    fn inspect_active_drag_files(&self) -> Result<Vec<PathBuf>>;
}
```

**Critique:**

| Aspect | Assessment |
|---|---|
| `Send + Sync` bound | Correct — needed for cross-thread use |
| Callback shape | Adequate but limited: `Fn(i32, i32, WheelMode, Vec<PathBuf>)` cannot express *drag ended*, *drag cancelled*, or *error* |
| Missing lifecycle | No `stop_listening`; no way to shut down a tap cleanly |
| `inspect_active_drag_files` as a separate method | **Conceptually wrong.** It implies payload can be polled independently of the drag event, which the feasibility analysis (A4 §2.2) shows is the unproven assumption. Payload should be delivered *with* the event or via the drop callback. |
| Error model | `Result<()>` loses the distinction between "no drag" and "permission denied" — a critical distinction for user-facing messaging |
| No permission surface | No way to query or request TCC state |
| No drag-end signal | The state machine (A7) cannot be built on this trait as written |

**Verdict:** the trait is a reasonable *first sketch* that captures the right intuition (abstract the OS), but it models the problem as "poll for files" when the evidence suggests the real shape is "receive a drag session with a payload and a lifecycle". It should be redesigned before implementation, not after.

### 7.2 Suggested trait shape (design guidance, not implementation)

The trait should express a **session lifecycle**, not a polling operation:

```text
trait DragInterception {
    fn start(&self, sink: Arc<dyn DragEventSink>) -> Result<PermissionState>;
    fn stop(&self);
}

enum DragEvent {
    DragBegan { cursor: Point, modifiers: Modifiers },
    DragModifiersChanged { modifiers: Modifiers },
    DragPayloadAvailable { paths: Vec<PathBuf>, source: PayloadSource },
    DragPayloadUnavailable { reason: PayloadUnavailableReason },
    DragEnded { cancelled: bool },
    Dropped { paths: Vec<PathBuf> },
}
```

Rationale, tied to evidence:
- `DragPayloadUnavailable` makes the A4 §3.1 sub-problem 4 failure **explicit and handleable**, rather than a silent empty vector.
- `PermissionState` surfaces the TCC question (A4 §7) at startup rather than as a mysterious non-function.
- `Dropped` carries the authoritative paths, honouring the A4 §5 rule that the drop is authoritative and cached paths are advisory.

This is guidance for Phase 3/4 design. **It is not to be implemented in Phase 0.**

### 7.3 Cross-platform reality check

The PRD (§4.1) specifies three full platform implementations including Linux X11 (XDND) and Wayland (`wlr-layer-shell` + `xdg-desktop-portal`).

| Platform | Effort | Risk | Assessment |
|---|---|---|---|
| macOS | High | High (unproven payload) | Reference platform; justified |
| Windows | High | Medium (OLE `IDropTarget` is well-documented) | Deferrable |
| Linux X11 | High | Medium–High (XDND timing) | Deferrable |
| Linux Wayland | **Very high** | **Very high** — global cursor coordinates are deliberately restricted; `wlr-layer-shell` is compositor-specific (works on wlroots-based compositors, not GNOME) | **Should be explicitly de-scoped or documented as best-effort** |

The PRD's claim of uniform behaviour across all three (and Wayland specifically) is not credible without qualification. Wayland's security model exists precisely to prevent what this application does. This should be acknowledged in the PRD rather than discovered in Phase 7.

**Recommendation:** declare macOS the reference platform. Keep the trait abstraction (it costs little), but do not let cross-platform concerns shape macOS decisions. The PRD's "cross-platform parity" success metric (`PRD.md:220`) should be restated as "macOS parity with the benchmark; other platforms best-effort".

---

## 8. Recommended Future Architecture

Presented as a **target**, not an instruction to create directories now. It is deliberately close to what already exists, to preserve the good parts.

### 8.1 Target module structure

```text
src-tauri/src/
├── main.rs                 # Thin: builder, plugins, invoke_handler, .run()
├── lib.rs                  # run() entry for testability
├── domain/
│   ├── mod.rs              # WheelMode, FileCategory, WheelSlice, SliceAction,
│   │                       # FileTool, SystemAction, ActiveDragSession  ← EXISTS, move as-is
│   └── ids.rs              # Single source of truth for slice ID vocabulary  ← NEW, fixes AR-5
├── interaction/
│   ├── mod.rs              # Drag state machine (A7)                      ← NEW
│   ├── resolver.rs         # WheelResolver                                ← EXISTS, move as-is
│   └── dispatch.rs         # Slice → action routing                       ← derived from handler
├── platform/
│   ├── mod.rs              # DragInterception trait, DragEvent            ← REDESIGN existing trait
│   ├── macos/
│   │   ├── monitor.rs      # Event detection                              ← NEW (Phase 3)
│   │   ├── pasteboard.rs   # Payload probing                              ← NEW (Phase 3)
│   │   ├── drop_target.rs  # NSDraggingDestination                        ← NEW (Phase 3)
│   │   ├── permissions.rs  # TCC state                                    ← NEW (Phase 3)
│   │   └── window.rs       # AppKit panel/activation adjustments          ← NEW (Phase 4)
│   ├── windows/mod.rs      # Deferred
│   └── linux/mod.rs        # Deferred
├── convert/
│   ├── mod.rs              # ConversionEngine                             ← EXISTS, move as-is
│   ├── registry.rs         # Format matrix (fixes DOC-3/REQ-045)          ← NEW
│   ├── output.rs           # Non-destructive naming + atomic write        ← EXTRACT from engine
│   ├── jobs.rs             # Job queue + cancellation                     ← NEW (PRD §6)
│   └── providers/          # image, video, audio, pdf, doc, archive       ← NEW, phased
├── actions/
│   └── mod.rs              # SystemActionExecutor                         ← EXISTS, move + complete
├── ipc/
│   ├── mod.rs              # #[tauri::command] registrations              ← NEW
│   └── events.rs           # emit helpers                                 ← NEW
├── lifecycle/
│   ├── mod.rs              # Setup, tray, activation policy               ← NEW (Phase 4)
│   └── settings.rs         # Persisted preferences                        ← NEW (PRD §3.1)
└── diagnostics/
    └── mod.rs              # tracing init, error reporting                ← NEW (PRD observability)
```

### 8.2 Mapping to the reference architecture in the brief

| Brief's layer | Target module | Status today |
|---|---|---|
| Desktop Application Layer (lifecycle, menu bar, window manager, IPC) | `main.rs`, `lib.rs`, `lifecycle/`, `ipc/` | **Absent** (no Tauri integration) |
| Platform Integration Layer (macOS drag adapter, event monitor, permission adapter) | `platform/macos/` | **Stub only** |
| Interaction Layer (state machine, modifier mapping, context resolver, dispatcher) | `interaction/` | `resolver.rs` **exists**; rest absent |
| Conversion Core (inspector, registry, providers, queue, safe output) | `convert/` | `engine` **partially exists**; rest absent |
| Frontend (HUD, progress, shelf, settings, micro-editors) | `ui/` | **HUD exists**; others are in-page demos |
| Diagnostics (logging, error reporting, perf measurement) | `diagnostics/` | **Absent** |

### 8.3 Migration strategy — incremental, not a rewrite

The brief asks for incremental evolution. Here is the concrete sequence, ordered so that each step is independently verifiable.

**Step 1 — Make it a Tauri app (no logic changes).**
Add `[build-dependencies] tauri-build`, call `tauri_build::build()`, replace `main()` with a minimal `tauri::Builder`. Keep `WheelResolver` and `ConversionEngine` untouched. *Verification: a window opens.*

**Step 2 — Extract modules (pure moves, no logic changes).**
Move `WheelResolver` → `interaction/resolver.rs`, `ConversionEngine` → `convert/mod.rs`, domain types → `domain/mod.rs`. Add `lib.rs`. *Verification: `cargo test` runs; behaviour identical.*

**Step 3 — Fix the IPC contract.**
Add `#[serde(rename_all = "camelCase")]`, unify slice IDs in `domain/ids.rs`, register `execute_slice_action`, replace the silent-success fallback with an explicit error. *Verification: frontend invoke reaches Rust and returns a real result or a real error.*

**Step 4 — Redesign the interception trait.**
Replace the polling trait with a lifecycle/session trait (§7.2). No implementation yet — just the contract, informed by Phase 3 findings. *Verification: compiles; state machine can be written against it.*

**Step 5 — Implement the macOS platform layer.**
Per Phase 3 findings. *Verification: Phase 3 spike behaviour reproduces inside Tauri.*

**Step 6 — Build out conversion providers.**
One category at a time, each with tests and fixtures.

**Steps 1–3 are cheap and high-value and can happen before the Phase 3 spike resolves.** Steps 4–5 must wait for it. Step 6 is independent and can proceed in parallel.

### 8.4 What NOT to do

| Anti-pattern | Why to avoid |
|---|---|
| Rewriting from scratch | The resolver, engine, and domain types are sound; discarding them wastes the repository's only real assets |
| Building the full platform abstraction for 3 OSes now | Windows/Linux code would be unverifiable and would distort macOS decisions |
| Adopting Approach C (separate native module) before Phase 3 data | Adds a second windowing system before the first is understood |
| Keeping 25 unused dependencies "for later" | Slows every build; obscures what the project actually does |
| Implementing the state machine before the trait is right | Would encode the wrong lifecycle assumptions |

---

## 9. Architecture Audit Conclusion

**Strengths to preserve:**
1. The domain model is well-chosen and serialisable.
2. `WheelResolver` implements the contextual filtering the PRD requires, correctly, including the mixed-selection notice.
3. `ConversionEngine` has a genuine non-destructive naming strategy and a genuine atomic-write pattern.
4. `tauri.conf.json` is correctly v2-shaped, not leftover v1 — `frontendDist` and `app.windows` are right.
5. `capabilities/default.json` uses valid, verified v2 permission identifiers.
6. The `OsDragInterceptor` trait, while misdesigned in detail, shows the right instinct.

**Blocking weaknesses:**
1. **No Tauri integration whatsoever.** The crate does not reference the framework. This is the single reason the project cannot run.
2. **`build.rs` omits `tauri_build::build()`** and `tauri-build` is not a build dependency — so even adding `tauri::Builder` would fail without this fix.
3. **The IPC contract is triply mismatched** and its fallback reports false success.
4. **No native code exists**, and the required crates are declared but unused.
5. **Two `objc2` majors** in the tree will obstruct native work.
6. **25 unused dependencies** inflate and obscure the project.

**The architecture is salvageable and the migration is incremental.** The recommended path is: make it a Tauri app, extract modules, fix the IPC contract, then redesign the interception trait around whatever the Phase 3 experiment proves.

---

*End of Artifact 5.*
