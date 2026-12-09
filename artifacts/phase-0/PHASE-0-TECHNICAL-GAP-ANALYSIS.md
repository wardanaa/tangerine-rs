# PHASE 0 — Artifact 2: Technical Gap Analysis

**Project:** Tangerine-RS
**Artifact ID:** A2
**Audit mode:** Read-only
**Audit date:** 2026-10-23
**Companion artifacts:** A1 (Inventory), A3 (Traceability Matrix), A5 (Rust/Tauri Audit)

---

## 0. Method and Evidence Discipline

Every claim below carries an evidence class:

- **OBSERVED** — directly verified in repository content or safe local inspection.
- **DOCUMENTED** — asserted by `PRD.md` or `README.md`, not independently verified.
- **INFERRED** — technical conclusion drawn from observed evidence.
- **UNVERIFIED** — requires runtime testing or data not available in Phase 0.
- **BLOCKED** — not investigable under Phase 0 constraints.

The central rule applied throughout: **documentation is not implementation.** The PRD is treated as a specification of intent, and the README as a claim about setup. Neither is treated as evidence that functionality exists.

---

## 1. Executive Gap Summary

The PRD specifies a large, technically ambitious product: a menu-bar-resident, zero-click, mid-drag radial converter supporting eleven file categories, 275 conversion combinations, 26+ manipulation tools, and 6 system actions, on three operating systems, with sub-16 ms HUD latency, 25–35 MB idle memory, and 0.0 % idle CPU.

The repository contains:

- A **complete, interactive frontend UX prototype** operating on synthetic in-memory data.
- A **non-integrated Rust skeleton** that cannot create a window.
- **Stub implementations** for the single most technically critical capability (mid-drag interception).
- **Working code for exactly two operations**: single-format image conversion and WebP target-size compression.

The gap is therefore **not incremental feature distance but a foundational integration gap**: the application cannot currently launch.

| Dimension | PRD ambition | Observed reality | Distance |
|---|---|---|---|
| Launchable application | Yes | No | **Total** |
| Native drag interception | Core premise | Stubs returning `Ok(())` / empty `Vec` | **Total** |
| Conversion categories | 11 | 1 (images), partial | **~91 % missing** |
| Conversion combinations | 275 (DOCUMENTED) | 1 code path, ~7 usable image formats | **~97 % missing** |
| File tools | 26 (PRD) / 33 (enum) | 2 partially working | **~94 % missing** |
| System actions | 6 | 2 functional | **67 % missing** |
| Windows / Shelf / Tray | Required | None | **Total** |
| Tests | Implied by quality bars | 0 | **Total** |
| Packaging | `.app` + `.dmg` | No icons, no entitlements | **Total** |

---

## 2. PRD-to-Implementation Mapping

### 2.1 Desktop Application Foundation (Workstream B1)

| PRD requirement | PRD ref | Repository evidence | Status | Evidence class |
|---|---|---|---|---|
| Application runs silently in background as menu-bar icon | §2.1 L20 | No tray construction code; `tray-icon` feature enabled in `Cargo.toml:10` but `tauri` crate never referenced | **Absent** | OBSERVED |
| No conventional main window | §2.1 L20 | `tauri.conf.json:13-20` declares a 1180×760 `main` window — contradicts the PRD | **Contradicted** | OBSERVED |
| Tauri application initialization | §4.2 L152 | No `tauri::Builder`, no `generate_context!`, no `run()` | **Absent** | OBSERVED |
| Application lifecycle | implied | `main()` prints and returns `Ok(())`; process exits immediately | **Absent** | OBSERVED |
| macOS application configuration | §4.2 | `macOSPrivateApi: true` in config, but config is never consumed; no activation policy | **Inert** | OBSERVED |
| Window creation | §4.2 L153 | Declared in JSON only; no programmatic creation | **Inert** | OBSERVED |
| Pre-warmed hidden HUD window | §4.2 L153 | `radial-hud` declared `visible: false`, `transparent: true`, `alwaysOnTop: true` in JSON; never instantiated | **Declared only** | OBSERVED |
| Menu bar integration | §2.1, §4.2 | None | **Absent** | OBSERVED |
| Application shutdown behaviour | implied | None (no event loop) | **Absent** | OBSERVED |
| Frontend/backend communication | §4.2, UI L373-377 | Frontend calls `execute_slice_action`; no command registered | **Broken** | OBSERVED |

**Assessment:** the entire Desktop Application Foundation is absent. There is no Tauri integration of any kind in the Rust code. This is the single most consequential finding in the repository: **nothing in the current Rust code can produce a running application.**

### 2.2 Zero-Click Interaction (Workstream B2)

| PRD requirement | PRD ref | Repository evidence | Status | Evidence class |
|---|---|---|---|---|
| Detect drag from Finder | §2.1 L21, §4.1 L138 | `MacOsDragInterceptor::start_listening` — body is comments only, returns `Ok(())` (`main.rs:392-398`) | **Stub** | OBSERVED |
| `CGEventTap` on `kCGEventLeftMouseDragged` | §4.1 L138 | Named in a comment only; `core-graphics` crate never imported | **Documented only** | OBSERVED |
| Modifier-key detection (Shift/⌘/⌃) | §3.1 | No global modifier monitoring; frontend uses DOM `shiftKey`/`altKey`/`metaKey`/`ctrlKey` on in-page events (`ui/index.html:973-979`) | **Absent natively** | OBSERVED |
| File payload acquisition mid-drag | §4.1 L139 | `inspect_active_drag_files` returns `Ok(Vec::new())` (`main.rs:400-404`); the claim that `.drag` pasteboard holds `public.file-url` from drag start is a comment | **Stub** | OBSERVED |
| `NSPasteboardNameDrag` reading | §4.1 L139 | Named in comment; `objc2-app-kit` never imported | **Documented only** | OBSERVED |
| Mid-drag interaction state | §2.1 | `ActiveDragSession` struct exists (`main.rs:126-136`) but is only constructed once from a hard-coded demo path (`main.rs:682-683`) | **Data model only** | OBSERVED |
| Overlay activation | §2.1 L22 | Frontend `showRadialHudOverlay` operates inside the page (`ui/index.html:1032-1040`) | **Demo only** | OBSERVED |
| Selection and drop handling | §2.1 L22 | Frontend `pointerup` handler resolves hovered slice and executes (`ui/index.html:999-1015`) | **Demo only** | OBSERVED |
| Drag cancellation | §2.1 | Frontend logs "HUD CANCEL" if released in centre (`ui/index.html:1012`); no native path | **Demo only** | OBSERVED |

**Assessment:** the product's defining capability — reading a Finder drag payload mid-drag — **does not exist in any form**. The comments describe a hypothesis, and the accompanying crates are declared but unused. This is the highest-risk area in the project (see A4 and A8).

### 2.3 Radial HUD (Workstream B3)

| PRD requirement | PRD ref | Repository evidence | Status | Evidence class |
|---|---|---|---|---|
| Circular multi-slice menu | §2.2 L26-29 | `createAnnularSlicePath` + `renderRadialSvgSlices` produce real SVG annular slices (`ui/index.html:885-953`) | **Implemented (in-page)** | OBSERVED |
| Convert Formats wheel | §2.2 L32 | `buildSlicesForDrag` → `CONVERSION_CANDIDATES` (`ui/index.html:835-853`) | **Implemented (demo)** | OBSERVED |
| File Tools wheel | §2.2 L33 | `TOOLS_BY_CATEGORY` (`ui/index.html:423-468`) | **Implemented (demo)** | OBSERVED |
| File Actions wheel | §2.2 L34 | 6 actions (`ui/index.html:813-820`) | **Implemented (demo)** | OBSERVED |
| Contextual action filtering | §2.2 L30 | Hides source format from conversion list (`ui/index.html:837-839`); backend equivalent at `main.rs:272` | **Implemented (both sides)** | OBSERVED |
| Mixed-selection notice | §2.2 L30 | `categories.length > 1` → notice (`ui/index.html:824-831`; `main.rs:208-221`) | **Implemented (both sides)** | OBSERVED |
| Pointer hit-testing | §2.2 | Angle/distance hit-test (`ui/index.html:1052-1078`) | **Implemented (in-page)** | OBSERVED |
| Animation | §2.2 L27 | CSS transitions (`ui/index.html:24-34`), 140–160 ms | **Implemented (in-page)** | OBSERVED |
| Overlay positioning at cursor | §2.2 L27 | Clamped to viewport, not screen (`ui/index.html:986-988`) | **Partial** | OBSERVED |
| Tangerine highlight on hover | §2.2 L29 | Gradient fill + scale on hovered slice (`ui/index.html:934-937`) | **Implemented** | OBSERVED |
| Separate transparent OS window | §4.2 L153 | Not used; HUD renders inside the same page as the demo | **Absent** | OBSERVED |
| Multi-display / Retina coordinate handling | implied | None; no `scale_factor` handling anywhere | **Absent** | OBSERVED |

**Assessment:** the HUD is the repository's strongest asset. It is a genuine, working radial-wheel implementation with correct slice geometry, hit-testing, contextual filtering, and hover feedback. Its limitation is *context*: it runs in a normal 1180×760 page, not in a transparent always-on-top overlay at the cursor, and it is driven by mouse events inside that page rather than by an OS drag.

### 2.4 Conversion Capabilities (Workstream B4)

| Category | PRD formats (input → output) | Repository capability | Status | Evidence class |
|---|---|---|---|---|
| Images | JPG/PNG/WebP/HEIC/TIFF/AVIF/BMP/SVG/GIF → JPG/PNG/WebP/HEIC/TIFF/AVIF/BMP/PDF/DOCX | `image::open` + `save_with_format`; real for jpg/png/webp/tiff/bmp/gif/avif. **HEIC input impossible** (crate has no HEIC decoder); **HEIC output impossible**; **PDF/DOCX output impossible** | **Partial** | OBSERVED |
| Video | MP4/MOV/MKV/WebM/AVI/WMV/GIF → many | No video code at all; `ffmpeg-next` not a dependency | **Absent** | OBSERVED |
| Audio | MP3/M4A/WAV/FLAC/OGG/Opus/AIFF/WMA → same set | No audio code; `symphonia`, `hound`, `lofty` declared but unused | **Absent** | OBSERVED |
| PDF | PDF → DOCX/PPTX/XLSX/JPG/PNG/EPUB/TXT/MD | No PDF code; `lopdf`, `printpdf` declared but unused | **Absent** | OBSERVED |
| Documents | DOCX/MD/TXT/RTF/ODT/Pages → PDF/DOCX/MD/TXT/EPUB/HTML/JPG/PNG | No document code; `pulldown-cmark` unused | **Absent** | OBSERVED |
| Presentations | PPT/PPTX/ODP/Key → PDF/JPG/PNG | No code | **Absent** | OBSERVED |
| Spreadsheets | XLSX/XLS/ODS/CSV/TSV → PDF/XLSX/ODS/CSV/TSV | No code; `calamine`, `rust_xlsxwriter`, `csv` unused | **Absent** | OBSERVED |
| E-books | EPUB → PDF/DOCX/TXT/MD/HTML | No code | **Absent** | OBSERVED |
| Subtitles | SRT/VTT → SRT/VTT/TXT | No code | **Absent** | OBSERVED |
| Archives | ZIP/TAR/GZIP/RAR/7Z → ZIP/TAR/GZIP | No code; `zip`, `tar`, `flate2`, `sevenz-rust` unused; **`unrar` not a dependency** | **Absent** | OBSERVED |
| Batch processing | §3.2 image batch | `convert_batch_images` uses `rayon::par_iter` (`main.rs:490-497`) — real parallelism | **Implemented (images)** | OBSERVED |

**Assessment:** of eleven declared categories, **one** has real conversion code, and even that one cannot honour the PRD's own input list (HEIC is named as the flagship example in PRD §5.1 and is not decodable by the chosen crate). The remaining ten categories are entirely absent.

### 2.5 System Utilities (Workstream B5)

| Action | PRD ref | Repository evidence | Status | Evidence class |
|---|---|---|---|---|
| AirDrop / Native Share | §3.4 | `trigger_native_share` is an empty function with a comment (`main.rs:652-657`) | **Stub** | OBSERVED |
| Float (Floating Shelf) | §3.4, §5.3 | Pushes paths into `Arc<Mutex<Vec<PathBuf>>>` (`main.rs:590-597`); no window, no UI | **Partial (in-memory only)** | OBSERVED |
| Copy | §3.4 | Falls into an empty match arm with the comment "handled by OS-specific file op handler" that does not exist (`main.rs:611-613`) | **Stub** | OBSERVED |
| Move | §3.4 | Same empty arm (`main.rs:611-613`) | **Stub** | OBSERVED |
| Copy Path | §3.4 | `arboard::Clipboard::set_text` with joined paths (`main.rs:579-589`) — real | **Implemented** | OBSERVED |
| Open in Terminal | §3.4 | `Command::new("open").args(["-a","Terminal"]).arg(dir).spawn()` (`main.rs:618-626`) — real on macOS | **Implemented** | OBSERVED |
| Floating Shelf window | §2.2 L35-36 | None; frontend shelf is an in-page `<div>` (`ui/index.html:184-206`) | **Absent** | OBSERVED |
| Micro-editor windows | §2.2 L37-39 | In-page modal (`ui/index.html:265-288`); no separate window | **Demo only** | OBSERVED |
| Progress popover | §2.2 L38 | In-page card driven by `setTimeout` (`ui/index.html:1148-1192`) | **Demo only** | OBSERVED |

**Assessment:** two of six system actions are genuinely implemented, and both are the two easiest. The three most product-defining (Share, Float-as-window, Move) are stubs.

### 2.6 Non-Functional Requirements (Workstream B6)

| NFR | PRD ref | Repository evidence | Status | Evidence class |
|---|---|---|---|---|
| No outbound network for file processing | §6 L200 | No network client code in Rust. But frontend loads Tailwind + Google Fonts from CDNs (`ui/index.html:7-10`); `tauri` dependency pulls `reqwest` (visible in `Cargo.lock` around line 5450) | **Not enforced; partly contradicted** | OBSERVED |
| Network sandbox entitlement removed on worker process | §6 L201 | No entitlements file of any kind | **Absent** | OBSERVED |
| HUD spawn latency ≤ 16 ms | §6 L203 | No HUD window exists; frontend uses CSS transitions | **Unverifiable** | UNVERIFIED |
| Idle memory 25–35 MB | §6 L204 | No running application to measure | **Unverifiable** | UNVERIFIED |
| Idle CPU 0.0 % | §6 L205 | No running application to measure | **Unverifiable** | UNVERIFIED |
| Source files never overwritten | §6 L207 | `resolve_non_destructive_output_path` probes for collisions and increments a counter (`main.rs:464-486`) | **Partially implemented** | OBSERVED |
| Incremental suffix `foto (1).jpg` | §6 L207 | Implemented as `"{stem} ({counter}).{ext}"` (`main.rs:480`) | **Implemented** | OBSERVED |
| Atomic write via `.tmp` then rename | §6 L208 | `tempfile` in same directory + `persist()` (`main.rs:508-524`) | **Implemented, with a caveat** | OBSERVED |
| Error handling | implied | `anyhow::Result` throughout; several `.unwrap()` on mutexes | **Partial** | OBSERVED |
| Structured logging | implied | None; single `println!` in `main()` | **Absent** | OBSERVED |

**Assessment:** the two filesystem-safety claims (non-destructive naming and atomic write) are the only NFRs with real, defensible code behind them. The offline claim is *not* enforced and is actively contradicted by the frontend's CDN dependencies. The performance claims cannot be evaluated because no application exists to measure.

### 2.7 Detailed NFR caveats worth recording

**Atomic write caveat (OBSERVED).** `main.rs:521-524` calls `temp_file.persist(&final_output)`. In `tempfile`, `persist()` overwrites an existing destination (it calls the internal `persist(..., true)` with overwrite enabled — verified in the vendored crate source). The code is nonetheless *safe in practice* because `resolve_non_destructive_output_path` was called first and selected a non-existent name. However, this is a **time-of-check/time-of-use pattern**: two concurrent conversions of the same source to the same target could both resolve the same free name and one would silently overwrite the other. `persist_noclobber()` would be the correct primitive. This is a real, if narrow, defect.

**Offline claim caveat (OBSERVED).** `capabilities/default.json` restricts *webview IPC commands*. It does not, and cannot, prevent native Rust code or a spawned subprocess from opening a socket. The README's parenthetical "0 % izin jaringan keluar" therefore overstates what the file does. Additionally, the `tauri` crate itself depends on `reqwest`, so an HTTP stack is linked into the binary regardless of whether application code uses it.

---

## 3. Implemented Features (with source evidence)

These are the only product behaviours backed by real code:

| # | Feature | Location | What it genuinely does | Limitation |
|---|---|---|---|---|
| 1 | Radial wheel slice geometry | `ui/index.html:885-953` | Computes correct SVG annular-sector paths, labels, hover styling | In-page only; fixed 420 px canvas |
| 2 | Radial wheel hit-testing | `ui/index.html:1052-1078` | Angle/distance → slice index, with inner/outer dead zones | Uses viewport coordinates only |
| 3 | Contextual format filtering | `ui/index.html:837-839`; `main.rs:272` | Excludes the source extension from the target list | Backend version unreachable |
| 4 | Mixed-selection detection | `ui/index.html:824-831`; `main.rs:208-221` | Detects >1 category, suppresses slices, shows notice | Backend version unreachable |
| 5 | File category classification | `main.rs:146-172` | Extension → `FileCategory` | Extension only; `infer` (magic bytes) unused |
| 6 | Tool list by category | `main.rs:285-346` | Builds tool slices; adds Create-PDF/Collage for multi-image | Backend version unreachable |
| 7 | Non-destructive output naming | `main.rs:464-486` | Probes existence, appends ` (n)` | TOCTOU race; see §2.7 |
| 8 | Atomic-ish image write | `main.rs:508-524` | Temp file in same dir → `persist` | Uses overwriting `persist`, not `persist_noclobber` |
| 9 | Single-image conversion | `main.rs:500-527` | `image::open` → `save_with_format` | Format-limited; no HEIC/PDF/DOCX |
| 10 | Batch image conversion | `main.rs:490-497` | `rayon` parallel map | Images only |
| 11 | Target-size compression | `main.rs:531-563` | Real 6-iteration binary search over WebP quality | WebP only; no JPEG/PNG variant |
| 12 | Copy Path | `main.rs:579-589` | Real clipboard write via `arboard` | — |
| 13 | Open in Terminal | `main.rs:618-626` | Real `open -a Terminal <dir>` | Hardcodes Terminal.app; iTerm2 unsupported |
| 14 | Floating shelf data store | `main.rs:590-597` | Deduplicated `Vec<PathBuf>` | No window, no persistence |

**Notably absent from this list:** any Tauri integration, any native drag interception, any window, any tray icon, any event emission, any registered IPC command.

---

## 4. Partial Features

| Feature | What exists | What is missing | Consequence |
|---|---|---|---|
| `OsDragInterceptor` abstraction | Trait definition + 3 cfg-gated structs | All method bodies | Abstraction is well-shaped but entirely unimplemented |
| `ActiveDragSession` model | Full struct with cursor, mode, files, category, slices, notice | Never populated from a real drag | Only used in a hard-coded demo call |
| `handle_execute_slice_action` | Slice-ID routing with 5 branches | Not a `#[tauri::command]`; nothing invokes it; slice IDs mismatch the generator | Dead code with an internal inconsistency |
| HUD as separate window | Window declared in `tauri.conf.json` | No creation code; HUD renders in-page instead | Architecture diverges from PRD §4.2 |
| Floating Shelf | Backend path store + frontend in-page panel | No window, no drag-out, no cross-app behaviour | PRD §5.3 flow impossible |
| Micro-editor | In-page modal with Compress/Redact/Trim variants | No real parameter application | PRD §5.2 flow produces a placeholder image |
| Progress reporting | In-page card with `setTimeout` milestones | No real job progress, no cancellation | Misleading UI |

### 4.1 Slice-ID contract mismatch (OBSERVED — concrete defect)

The backend generator and the backend consumer disagree, and the frontend matches neither exactly:

| Producer | ID format | Example |
|---|---|---|
| `main.rs:274` (Rust generator) | `convert_{fmt}` | `convert_jpg` |
| `main.rs:340` (Rust generator) | `tool_{tool:?}` | `tool_CompressImage` |
| `main.rs:363` (Rust generator) | `action_{action:?}` | `action_CopyPathToClipboard` |
| `ui/index.html:846` (frontend) | `conv_{fmt}` | `conv_jpg` |
| `ui/index.html:867` (frontend) | `tool_{id}` | `tool_CompressImage` |
| `ui/index.html:814-819` (frontend) | `act_{short}` | `act_path` |
| `main.rs:723` (Rust consumer) | `strip_prefix("conv_")` | matches frontend, **not** Rust generator |
| `main.rs:751,760,769` (Rust consumer) | `act_float`, `act_path`, `act_term` | matches frontend, **not** Rust generator |

**Consequence:** if the backend generator ever drives the UI, every conversion slice ID would fail the `conv_` prefix test and fall through to the default "success" response at `main.rs:778-782` — which returns `ok: true` while doing nothing. This is a **silent-failure path**: a conversion that reports success and produces no file. This must be reconciled before any IPC work.

### 4.2 Additional silent-failure path (OBSERVED)

`handle_execute_slice_action`'s fallback (`main.rs:778-782`) returns `ExecuteSliceResponse { ok: true, outputs: vec![], message: "Aksi {id} berhasil dijalankan." }` for *any* unrecognised slice ID. Combined with §4.1, unknown actions report success. This is a correctness and user-trust defect, not merely cosmetic.

---

## 5. Missing Features

Grouped by the work required, not by PRD ordering.

### 5.1 Blocking — application cannot launch

1. `tauri_build::build()` in `build.rs`.
2. `[build-dependencies] tauri-build` in `Cargo.toml`.
3. A `tauri::Builder` entry point with `generate_context!` and `.run()`.
4. `#[tauri::command]` registration for every frontend-invoked command.
5. Bundle icons (`src-tauri/icons/`) and `bundle.icon` in config.
6. macOS-only `bundle.targets` (or conditional target selection).
7. Resolution of the dual `objc2` 0.5/0.6 and `core-graphics` 0.24/0.25 duplication if native code is added.

### 5.2 Core product premise

8. macOS global event monitoring (`CGEventTap`) for drag and modifier detection.
9. Mid-drag file payload acquisition.
10. Native drag destination registration so the HUD can receive drops.
11. HUD overlay window shown at the cursor across displays and spaces.
12. Tray/menu-bar icon with accessory activation policy.

### 5.3 Processing coverage

13. Video pipeline (FFmpeg or equivalent) — 10 PRD tools.
14. Audio pipeline — 7 PRD tools.
15. PDF pipeline — 5 PRD tools.
16. Document/spreadsheet/presentation/e-book/subtitle conversion.
17. Archive extract/create.
18. HEIC/HEIF decode and encode.
19. Magic-byte type detection (the declared `infer` crate is unused).
20. EXIF read/write/strip (declared crates unused).
21. On-device redaction (optional feature, never enabled).

### 5.4 System integration

22. Native Share / AirDrop (`NSSharingService`).
23. Copy-to-clipboard as file objects (not text paths).
24. Move with destination picker.
25. Floating Shelf window with drag-out.
26. Separate micro-editor windows.

### 5.5 Engineering baseline

27. Tests (unit, integration, filesystem safety, platform).
28. CI workflow.
29. Structured logging and diagnostics.
30. Settings persistence (currently in-memory only).
31. Shortcut customisation (PRD §3.1 requires it; frontend shows static labels).
32. Entitlements and `Info.plist` usage descriptions.
33. `LICENSE` file.

---

## 6. Dead Code and Placeholders

| Item | Location | Nature | Evidence class |
|---|---|---|---|
| `handle_execute_slice_action` | `main.rs:717-783` | Fully implemented but never registered or called | OBSERVED |
| `MacOsDragInterceptor` | `main.rs:387-405` | Struct + trait impl; both methods are no-ops | OBSERVED |
| `WindowsDragInterceptor` | `main.rs:407-431` | Same; `cached_hover_files` never written | OBSERVED |
| `LinuxDragInterceptor` | `main.rs:433-453` | Same | OBSERVED |
| `OsDragInterceptor` trait | `main.rs:378-384` | No caller anywhere | OBSERVED |
| `trigger_native_share` | `main.rs:652-657` | Empty body, comment only | OBSERVED |
| `CopyToClipboard` / `MoveToFolder` arms | `main.rs:611-613` | Empty, with a reference to a handler that does not exist | OBSERVED |
| `AppState.active_session` | `main.rs:665` | Written once in `main()`, never read | OBSERVED |
| `AppState.floating_shelf_items` | `main.rs:666` | Passed around, never surfaced to UI | OBSERVED |
| `WheelResolver::build_session` | `main.rs:176-242` | Called only from the demo in `main()` | OBSERVED |
| 25 of 33 dependencies | `Cargo.toml:8-77` | Zero code references | OBSERVED |
| `local-ai-redact` feature | `Cargo.toml:81` | Optional, not default, no code uses `ort` | OBSERVED |
| `.taurignore` entries | `src-tauri/.taurignore:1-2` | All three paths nonexistent | OBSERVED |
| Demo file path | `main.rs:682` | `/Users/demo/Pictures/holiday.heic` — fictional | OBSERVED |
| Frontend synthetic blobs | `ui/index.html:553-611` | Generates placeholder images/text, not conversions | OBSERVED |
| Frontend "IPC log" | `ui/index.html:513-528` | Renders plausible-looking Rust logs that no Rust code produced | OBSERVED |
| "Tauri v2 Native Connected" badge | `ui/index.html:541` | Text set only when `window.__TAURI__` exists; in a browser it never appears, but the default badge text (line 63-65) still reads "Live Offline Engine + Tauri v2 Ready" | OBSERVED |

**Note on the frontend log panel:** because the demo appends entries such as `'Rayon parallel pool · Menulis file sementara (.tangerine_tmp)'` and `'Disimpan di sebelah asli: "..."'` while performing no filesystem work, a casual reviewer could reasonably conclude conversions are occurring. This is a documentation/communication hazard and should be corrected in Phase 4.

---

## 7. Architecture Inconsistencies

| # | Inconsistency | Evidence | Impact | Evidence class |
|---|---|---|---|---|
| AR-1 | README describes `build.rs` as the "Skrip build Tauri", but it never calls Tauri's build API | `README.md:14`; `build.rs:1-3` | Blocks all Tauri codegen, capability validation, bundling | OBSERVED |
| AR-2 | `tauri.conf.json` declares windows that the binary never creates | `tauri.conf.json:12-33`; no `generate_context!` | Config is decorative | OBSERVED |
| AR-3 | README/PRD describe a pre-warmed separate HUD window; frontend renders the HUD in the same page as a demo file manager | `PRD.md:153`; `ui/index.html:239-260` | Wrong windowing architecture; must be split | OBSERVED |
| AR-4 | Frontend cites `src-tauri/src/os_drag_interceptor.rs`; no such file exists | `ui/index.html:376` | Documentation drift; misleads implementers | OBSERVED |
| AR-5 | Slice ID producers and consumers use different prefixes | `main.rs:274,340,363` vs `main.rs:723,751,760,769` vs `ui/index.html:814-867` | Silent no-op "success" | OBSERVED |
| AR-6 | PRD §2.1 says "no conventional main window"; config declares a 1180×760 resizable window | `PRD.md:20`; `tauri.conf.json:13-20` | Direct contradiction | OBSERVED |
| AR-7 | `capabilities/default.json` scopes permissions to windows `main` and `radial-hud`, but no command registration exists to scope | `capabilities/default.json:5` | Capability set is meaningless today | OBSERVED |
| AR-8 | Backend uses `snake_case` serde field names (`cursor_x`, `target_ext`); frontend sends `sliceId`/`files`; no `rename_all` anywhere | `main.rs:126-136,702-707`; `ui/index.html:1106-1108` | IPC deserialisation would fail as written | OBSERVED |
| AR-9 | Two `objc2` majors (0.5, 0.6) and two `core-graphics` majors (0.24, 0.25) are resolved | `Cargo.lock:3350,3360,884,897` | Type incompatibility if native code mixes them; larger binary | OBSERVED |
| AR-10 | All logic in a single 783-line `main.rs` with no module boundaries | `src-tauri/src/main.rs` | Untestable, unparallelisable, hostile to the platform abstraction the PRD requires | OBSERVED |
| AR-11 | `bundle.targets` includes four non-macOS target types | `tauri.conf.json:37` | macOS bundle build will not be clean | OBSERVED |
| AR-12 | `withGlobalTauri: true` plus remote CDN scripts and no CSP | `tauri.conf.json:11`; `ui/index.html:7-10` | Unrestricted remote script execution inside the webview | OBSERVED |
| AR-13 | Frontend `invoke` payload omits `targetKb`, which `compress_image_to_exact_size` requires | `ui/index.html:1106-1108`; `main.rs:706,738` | Compression would silently default to 250 KB | OBSERVED |

---

## 8. Documentation Inconsistencies

### 8.1 PRD internal inconsistencies

| # | Inconsistency | Evidence | Proposed interpretation |
|---|---|---|---|
| DOC-1 | **"26 tools" vs actual enumeration.** PRD §3.3 is titled "Spesifikasi 26 Alat" and §2.2 line 33 repeats "26 alat", but the sub-sections enumerate **10 + 10 + 7 + 5 = 32** items. | `PRD.md:33,72`; headers at `PRD.md:76,88,100,109`; items at `PRD.md:77-86,89-98,101-107,110-114` | Treat 32 as authoritative; the "26" figure is stale. Note the Rust enum already has **33** variants (it splits "Remove Background" and "Read QR Code", which PRD merges as item 10 in the image list). Recommend the PRD be corrected to a single enumerated list. |
| DOC-2 | **Image category header says "9 Alat + Utilitas" but lists 10 numbered items.** | `PRD.md:76` vs `PRD.md:77-86` | The "+ Utilitas" phrasing is ambiguous. Items 9 and 10 (Collage, Remove-BG/QR) appear to be the extras. |
| DOC-3 | **"275 conversion combinations" is asserted but never enumerated.** No matrix in the PRD yields 275. | `PRD.md:32` | Unverifiable marketing-derived figure. Recommend replacing with a generated, testable matrix derived from §3.2. |
| DOC-4 | **Conversion vs manipulation boundary is undefined.** "Compress" appears as a *tool* for image/video/audio/PDF, but several compressions are arguably format conversions. | `PRD.md:77,89,101,110` vs §3.2 | Recommend an explicit rule: a *conversion* changes the container/codec; a *tool* preserves it. |
| DOC-5 | **Non-destructive guarantee vs the Move action.** §6 forbids deleting/moving source files; §3.4 action 4 is literally "Move … memindahkan file asli" (move the original). | `PRD.md:207` vs `PRD.md:125` | Recommend: the non-destructive guarantee applies to *conversion and tool outputs*; Move is an explicit, user-confirmed exception that must warn. |
| DOC-6 | **Modifier mapping is ambiguous on macOS.** §2.2 gives File Tools as "⌘ or ⌥+⇧"; §3.1 gives "⌘ or ⌥+⇧"; the UI footer says "Alt / ⌘". Meanwhile ⇧ alone is Convert, so "⌥+⇧" overlaps the Convert trigger. | `PRD.md:33,52`; `ui/index.html:392` | Recommend: resolve precedence explicitly (e.g. ⌥+⇧ wins over bare ⇧), and test ⌘-drag against Finder's own semantics (⌘-drag moves items on the same volume). |
| DOC-7 | **Cross-platform parity is asserted but not architecturally bounded.** §3 claims uniform behaviour on macOS/Windows/Linux including Wayland, where global cursor coordinates are intentionally restricted. | `PRD.md:43,145` | Recommend: declare macOS the reference platform and treat Linux/Wayland as best-effort with documented degradations. |
| DOC-8 | **Output-quality constraints are unspecified.** "300 DPI" is stated for PDF→image but no JPEG/WebP quality, colour-space, or metadata-preservation policy is defined for other conversions. | `PRD.md:64` | Recommend a per-format quality policy table with defaults. |
| DOC-9 | **Performance targets have no measurement procedure.** "≤16 ms", "25–35 MB", "0.0 % CPU", "<1.5 s", ">99.5 %". | `PRD.md:203-205,221,222` | Recommend defining hardware baseline, measurement tooling, and sampling method before these are used as acceptance gates. |
| DOC-10 | **"0.0 % CPU when idle" is physically unattainable** for any process performing event monitoring, which the design requires. | `PRD.md:205` vs `PRD.md:138` | Recommend restating as "below measurable threshold (< 0.1 % averaged over 60 s)". |
| DOC-11 | **PRD mandates macOS 13+ Apple Silicon parity but lists Intel as a target.** §"Target Platform" says "macOS (Apple Silicon & Intel)" while §1 notes the benchmark app is Apple-Silicon-only. | `PRD.md:5,11` | Recommend deciding Intel support explicitly; it affects dependency and CI choices. |
| DOC-12 | **§4.3 library table lists 12 crates that are not dependencies** (`ffmpeg-next`, `unrar`, `libheif-rs`, `mozjpeg-sys`, `oxipng`, `kamadak-exif`, `resvg`, `pdfium-render`, `docx-rs`, `epub`, `notify`, `trash`). | `PRD.md:160-172` vs `Cargo.toml:8-77` | PRD describes an intended stack, not the manifest. Recommend marking §4.3 as "proposed" rather than "used". |

### 8.2 README inconsistencies

| # | Inconsistency | Evidence |
|---|---|---|
| DOC-13 | Claims `capabilities/default.json` provides "0 % izin jaringan keluar" (zero outbound-network permission). A capability file governs webview command access, not native socket capability. | `README.md:17` |
| DOC-14 | Instructs `cd src-tauri && cargo tauri dev`, which will fail as configured (no `tauri_build::build()`, no Tauri entry point). | `README.md:36-39` |
| DOC-15 | States macOS build produces `.dmg` and `.app` in `target/release/bundle/dmg/` — no bundle can be produced today. | `README.md:46` |
| DOC-16 | Requires `rustup >= 1.80`; installed is 1.99.1, so this is satisfied, but no MSRV is declared in `Cargo.toml`. | `README.md:25`; `Cargo.toml:1-6` |
| DOC-17 | README is written in Indonesian while the project targets an international audience; all Phase 0 artifacts are English per instruction. | `README.md` (whole) |

### 8.3 Frontend-facing documentation inconsistencies

| # | Inconsistency | Evidence |
|---|---|---|
| DOC-18 | Modal claims the package is "siap dikompilasi dengan `cargo tauri build`" (ready to compile). It is not. | `ui/index.html:339` |
| DOC-19 | Modal cites `os_drag_interceptor.rs`, which does not exist. | `ui/index.html:376` |
| DOC-20 | Modal's `invoke` signature `{ sliceId, files, options }` does not match the Rust struct (`slice_id`, `files`, `target_kb`). | `ui/index.html:376` vs `main.rs:702-707` |
| DOC-21 | Footer asserts "100% Offline" while the page loads two remote CDNs. | `ui/index.html:391` vs `ui/index.html:7-10` |
| DOC-22 | Header badge asserts "Live Offline Engine + Tauri v2 Ready" unconditionally. | `ui/index.html:63-65` |

---

## 9. Prioritized Remediation Recommendations

Ordered by dependency, not by apparent size. Each item is scoped to a phase in A9.

### P0 — Must be resolved before anything else can be validated

| # | Recommendation | Justification | Phase |
|---|---|---|---|
| R-01 | Add `[build-dependencies] tauri-build = { version = "2", features = [] }` and call `tauri_build::build()` in `build.rs`. | Without it Tauri codegen, capability validation, and bundling cannot run. | 2 |
| R-02 | Replace the demo `main()` with a real `tauri::Builder` + `generate_context!` + `.run()`. | The process currently exits immediately. | 2 |
| R-03 | Create `src-tauri/icons/` and set `bundle.icon`. | Required for `.app`/`.dmg`. | 2 |
| R-04 | Restrict `bundle.targets` to macOS targets (`app`, `dmg`) for this host. | Four listed targets are unbuildable on macOS. | 2 |
| R-05 | Free disk space; the existing `target/` is 2.9 GiB with only 6.5 GiB free. | A full dependency rebuild plus bundling will not fit. | 1 |
| R-06 | Trim the dependency manifest to what is actually used before the first build. | 25 unused deps inflate compile time, binary size, and audit surface. | 2 |

### P1 — Required for the product's defining capability

| # | Recommendation | Justification | Phase |
|---|---|---|---|
| R-07 | Build a **standalone native spike** (outside the Tauri app) proving or disproving that a Finder drag payload is readable mid-drag. | This is the project's single largest unknown; everything else is conventional engineering. | 3 |
| R-08 | Reconcile slice-ID prefixes and serde field naming across Rust and JS before wiring IPC. | Current mismatch produces silent false "success". | 4 |
| R-09 | Replace the catch-all success fallback with an explicit `UnknownAction` error. | Prevents silent no-ops. | 4 |
| R-10 | Split `main.rs` into modules (`domain`, `interaction`, `platform`, `convert`, `actions`, `ipc`). | Enables testing and the platform abstraction the PRD requires. | 4 |

### P2 — Required for shipping a real converter

| # | Recommendation | Justification | Phase |
|---|---|---|---|
| R-11 | Vendor Tailwind and fonts locally; remove all CDN references; add a CSP. | The offline claim is currently false and the webview is unrestricted. | 4 |
| R-12 | Implement magic-byte detection using the already-declared `infer` crate. | Extension-only detection is trivially wrong for renamed files. | 5 |
| R-13 | Adopt `persist_noclobber` and an atomic-claim strategy for output names. | Closes the TOCTOU overwrite race. | 5 |
| R-14 | Add FFmpeg integration (bundled sidecar or `ffmpeg-next`) behind a feature flag. | Unlocks video and audio (17 of 32 tools). | 5+ |
| R-15 | Implement HEIC decode/encode. | PRD's flagship example (`holiday.heic`) is currently impossible. | 5 |

### P3 — Engineering baseline

| # | Recommendation | Justification | Phase |
|---|---|---|---|
| R-16 | Add unit tests for `WheelResolver`, `resolve_non_destructive_output_path`, and the compressor. | These are the only pure functions available to test today. | 2 |
| R-17 | Add CI (build + clippy + test) on `macos-14` (ARM64). | No verification exists at all. | 2 |
| R-18 | Add structured logging (`tracing`) and a diagnostics path. | Required to debug the drag interceptor. | 3 |
| R-19 | Add `LICENSE` matching the declared MIT. | Manifest/legal inconsistency. | 2 |
| R-20 | Correct the PRD's tool count, conversion-count claim, and modifier table. | Prevents downstream work against a false spec. | 1 |

### Explicitly deferred

- Windows and Linux implementations (PRD §4.1) — architecturally noted, not built.
- Wayland support — technically contested; see A4.
- On-device ONNX redaction — optional feature; needs model assets and licensing review.
- Any cross-platform abstraction layer beyond the existing `OsDragInterceptor` trait.

---

## 10. Gap Analysis Conclusion

The repository is best understood as **a high-quality UX prototype attached to an unimplemented backend**. The frontend demonstrates that the interaction concept is designable and renderable. The Rust code demonstrates that the author understood the required abstractions (an OS interceptor trait, a contextual resolver, a non-destructive conversion engine, a system-action executor).

What is missing is everything that connects those abstractions to a running macOS process: Tauri initialisation, window management, native event monitoring, drag payload access, and ten of eleven conversion categories.

Critically, **the hardest unknown is not in the code at all**. Whether another process can read a Finder drag payload mid-drag, without Accessibility-level intrusion and without destroying the drag, is an open macOS-platform question that no amount of code reading can settle. It must be answered experimentally before the product's architecture is committed. See A4.

---

*End of Artifact 2.*
