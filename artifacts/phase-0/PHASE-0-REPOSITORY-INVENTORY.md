# PHASE 0 — Artifact 1: Repository Inventory

**Project:** Tangerine-RS
**Artifact ID:** A1
**Audit mode:** Read-only
**Audit date:** 2026-10-23
**Repository root:** `/Users/wardana/Downloads/tangerine-rs`
**Artifact location convention:** `artifacts/phase-0/` (created by this audit; no pre-existing assessment directory was found)

---

## 1. Environment Summary

| Attribute | Observed value | Evidence class |
|---|---|---|
| Machine architecture | `arm64` | OBSERVED (`uname -m`) |
| OS | macOS 15.6.1, build 24G90 | OBSERVED (`sw_vers`) |
| CPU cores | 8 | OBSERVED (`sysctl hw.ncpu`) |
| Physical memory | 17179869184 bytes (16 GiB) | OBSERVED (`sysctl hw.memsize`) |
| Free disk space | ~6.5 GiB available of 228 GiB (97% used) | OBSERVED (`df -h .`) |
| Xcode tooling | `/Library/Developer/CommandLineTools` | OBSERVED (`xcode-select -p`) |
| clang | `/Library/Developer/CommandLineTools/usr/bin/clang` | OBSERVED (`xcrun --find clang`) |
| Rust compiler | `rustc 1.99.1 (58cf8f9c3 2026-10-13)` | OBSERVED |
| Cargo | `cargo 1.99.1 (5f94df478 2026-08-27)` | OBSERVED |
| Rustup host | `aarch64-apple-darwin` | OBSERVED |
| Installed targets | `aarch64-apple-darwin` only | OBSERVED |
| Tauri CLI | `tauri-cli 2.12.4` | OBSERVED (`cargo tauri --version`) |
| Homebrew | `/opt/homebrew/bin/brew`, Homebrew 7.0.10 | OBSERVED |
| ffmpeg / ffprobe | `/opt/homebrew/bin/ffmpeg`, `/opt/homebrew/bin/ffprobe` | OBSERVED |
| Node / npm | `v22.23.4` (via lerd shim) | OBSERVED |

> The toolchain is a **native Apple Silicon ARM64 host with an ARM64-default Rust toolchain**. No cross-compilation target is installed and none is required for the stated objective.

### Disk-space caution

Only ~6.5 GiB is free. The existing ignored build tree `src-tauri/target/` already occupies **2.9 GiB**. A release build plus macOS bundling of a 704-package dependency graph (see §7) will very likely exhaust free space. This is a **provisioning prerequisite**, not a Phase 0 defect.

---

## 2. Git Baseline

| Field | Value | Evidence class |
|---|---|---|
| Repository root | `/Users/wardana/Downloads/tangerine-rs` | OBSERVED |
| Is a Git repository | Yes | OBSERVED |
| Current branch | `main` (tracking `origin/main`) | OBSERVED |
| Working tree | Clean — no modified, deleted, or untracked files | OBSERVED |
| HEAD commit | `5e96eeb3ae0156f6251898580f0269bf7265d8cb` | OBSERVED |
| HEAD summary | `chore: add .taurignore to exclude build artifacts and generated files` | OBSERVED |
| HEAD author/date | Made Wardana, 2026-10-23 23:34:29 +0800 | OBSERVED |
| Commit count | 4 | OBSERVED |
| Branches | `main`, `remotes/origin/main` | OBSERVED |
| Stashes | None | OBSERVED |
| Remote | `origin` → `https://github.com/wardanaa/tangerine-rs.git` | OBSERVED |

**Commit history (complete):**

```text
5e96eeb | 2026-10-23 23:34:29 +0800 | chore: add .taurignore to exclude build artifacts and generated files
16f6a9f | 2026-10-23 23:34:24 +0800 | chore: add .gitignore to exclude build artifacts
10da57b | 2026-10-23 23:34:15 +0800 | chore: update dependencies
3fad4ea | 2026-10-23 23:14:49 +0800 | initial commit
```

**Interpretation (INFERRED):** Four commits spanning ~20 minutes on a single day, three of which are chore/ignore-file commits. There is no feature-development history, no branch strategy, no tags, and no merge commits. This is consistent with a single-session scaffold, not an evolved codebase.

**Tracked file count:** 11.

---

## 3. Repository Tree

Complete inventory excluding `.git/` and the ignored `src-tauri/target/` build directory:

```text
tangerine-rs/
├── .gitignore                         (17 B)
├── PRD.md                             (28,242 B, 222 lines)
├── README.md                          (1,784 B, 48 lines)
├── artifacts/
│   └── phase-0/                       ← created by this audit
└── src-tauri/
    ├── .taurignore                    (2 lines)
    ├── Cargo.lock                     (7,392 lines)
    ├── Cargo.toml                     (81 lines)
    ├── build.rs                       (3 lines)
    ├── capabilities/
    │   └── default.json               (15 lines)
    ├── src/
    │   └── main.rs                    (783 lines)
    └── tauri.conf.json                (39 lines)
└── ui/
    └── index.html                     (1,475 lines)
```

**Ignored / non-tracked tree present on disk:**

```text
src-tauri/target/                      (2.9 GiB, git-ignored)
```

### Structure vs. the README's expected layout

The README (§"Struktur Proyek", lines 7–20) describes exactly the layout that exists. **The actual tree matches the README's documented layout.** The expected-vs-observed comparison therefore shows no missing *directories* — but the README's per-file *descriptions* are inaccurate:

| README claim (line) | Reality | Status |
|---|---|---|
| `ui/index.html` — "Komponen Frontend Radial Wheel HUD, Floating Shelf & Micro-Editor" (11) | Contains those UI components, but they operate on synthetic in-page demo data, not real files | OBSERVED (partial) |
| `Cargo.toml` — "Manifes dependensi Rust lintas platform" (13) | Accurate | OBSERVED |
| `build.rs` — "Skrip build Tauri" (14) | Does **not** call `tauri_build::build()`; only prints a rerun directive | OBSERVED (false claim) |
| `tauri.conf.json` — "Konfigurasi jendela HUD transparan & bundle lintas OS" (15) | File exists and describes such windows, but is never consumed by the binary | OBSERVED (inert) |
| `capabilities/default.json` — "Hak akses window & event lokal (0% izin jaringan keluar)" (17) | File exists; it constrains *webview* capability, not native process networking | OBSERVED (misleading) |
| `main.rs` — "Engine konversi atomik, Binary Search kompresi, & OS Drag Interceptor" (19) | Contains a real single-format image conversion path, a real binary-search WebP compressor, and **stub** OS interceptors | OBSERVED (mixed) |

---

## 4. Backend Inventory (`src-tauri/src/`)

**Files present:** exactly one — `main.rs`.

There are **no modules**, no `lib.rs`, no `mod` declarations, no submodule directories, and no platform-specific source directories. Everything is a single 783-line file.

### Declared internal "modules"

`main.rs` documents six conceptual modules in its header doc-comment (lines 6–12). These are **section comments inside one file**, not Rust modules:

| Documented module | Actual form | Lines | Real implementation? |
|---|---|---|---|
| `domain` | Section comment + type definitions | 23–136 | Data types only; real |
| `wheel_resolver` | `struct WheelResolver` + impl | 138–370 | Real logic; used only in a demo call |
| `os_drag_interceptor` | Trait + 3 cfg-gated structs | 372–453 | **Stub only** — all bodies return empty/`Ok(())` |
| `conversion_engine` | `struct ConversionEngine` + impl | 455–564 | Partially real (image-only) |
| `system_actions` | `struct SystemActionExecutor` + impl | 566–658 | Partially real; two arms are empty |
| `hud_controller` | Section comment + `AppState` + `main()` | 660–696 | **No HUD control exists** |

### Public API surface

| Item | Kind | Lines |
|---|---|---|
| `WheelMode` | enum (3 variants) | 28–36 |
| `FileCategory` | enum (12 variants) | 39–53 |
| `WheelSlice` | struct | 56–62 |
| `SliceAction` | enum (3 variants) | 65–70 |
| `FileTool` | enum (33 variants) | 73–112 |
| `SystemAction` | enum (6 variants) | 115–123 |
| `ActiveDragSession` | struct | 126–136 |
| `WheelResolver` | struct + 5 fns | 142–370 |
| `OsDragInterceptor` | trait | 378–384 |
| `MacOsDragInterceptor` / `WindowsDragInterceptor` / `LinuxDragInterceptor` | structs | 387–453 |
| `ConversionEngine` | struct + 4 fns | 459–564 |
| `SystemActionExecutor` | struct + 3 fns | 570–658 |
| `AppState` | struct | 664–676 |
| `main` | fn | 678–696 |
| `ExecuteSliceRequest` / `ExecuteSliceResponse` | structs | 702–714 |
| `handle_execute_slice_action` | fn | 717–783 |

### Critical backend structural facts

1. **`main.rs` contains no reference to the `tauri` crate at all.** Verified: a case-sensitive search for the token `tauri` in `src-tauri/src/main.rs` returns zero matches. There is no `tauri::Builder`, no `generate_context!`, no `invoke_handler`, and no `#[tauri::command]`.
2. **`main()` is a print-and-exit program.** It builds one hard-coded `ActiveDragSession` from the fictitious path `/Users/demo/Pictures/holiday.heic`, prints a line to stdout, stores the session, and returns `Ok(())`. No window is created; the process terminates immediately.
3. **All three `OsDragInterceptor` implementations are non-functional.** `start_listening` ignores its callback parameter and returns `Ok(())`; `inspect_active_drag_files` returns an empty vector. The only non-comment content is prose describing what "the actual implementation" would do.
4. **Declared native macOS crates are never used.** `core-graphics`, `objc2`, `objc2-foundation`, and `objc2-app-kit` appear in `Cargo.toml` and `Cargo.lock` but are never imported in any source file.
5. **`handle_execute_slice_action` is dead code.** It is a plain function, not a registered command, and nothing calls it.

---

## 5. Frontend Inventory (`ui/`)

**Files present:** exactly one — `index.html` (1,475 lines, self-contained HTML + inline CSS + inline JavaScript).

| Attribute | Observation | Evidence class |
|---|---|---|
| Framework | None. Vanilla ES5-style JavaScript in an IIFE | OBSERVED |
| Build step | None. No bundler, no `package.json`, no lockfile | OBSERVED |
| JS dependencies | None bundled; no `node_modules` | OBSERVED |
| CSS framework | Tailwind **CDN** (`https://cdn.tailwindcss.com/3.4.17`, line 7) | OBSERVED |
| Web fonts | Google Fonts CDN (lines 8–10) | OBSERVED |
| Offline-capable as written | **No** — requires network for styling and typography | OBSERVED |
| Tauri bridge usage | `window.__TAURI__.core.invoke` and `window.__TAURI__.event.listen` | OBSERVED (lines 531–550) |
| Registered Rust commands invoked | `execute_slice_action` (line 1106) | OBSERVED |
| Rust command registration | **Absent** in backend | OBSERVED |
| Multiple-window support | None; no window label routing, no `getCurrentWindow` usage | OBSERVED |

### Frontend UI surfaces present

- Top bar with mode switcher (Convert / Tools / Actions), platform simulator dropdown, Settings, "Tauri Bridge & Config" modal, Reset.
- Simulated Finder/Explorer/Nautilus file grid with 8 synthetic file entries (lines 401–410).
- Radial HUD overlay with SVG annular-slice geometry (lines 239–260, 877–953).
- Floating Shelf panel (lines 183–206).
- Progress popover + "Rust IPC Log" panel (lines 208–231).
- Micro-editor modal for Compress / Redact / Trim (lines 265–288, 1245–1289).
- Settings modal with output-naming style selector (lines 293–329).
- "Tauri Bridge & Config" documentation modal (lines 334–387).

### What the frontend actually does at runtime

| Behaviour | Reality | Evidence |
|---|---|---|
| Drag detection | In-page `pointerdown` → `pointermove` → `pointerup` on rendered cards. Not OS-level. | lines 714–720, 955–1019 |
| Modifier detection | `event.shiftKey` / `altKey` / `metaKey` / `ctrlKey` on DOM pointer events | lines 973–979, 1080–1088 |
| File payload | Synthetic objects `{id, name, sizeKB, category, ext}`; no filesystem paths | lines 401–410 |
| "Conversion" | `canvas.toBlob()` renders a gradient placeholder image, or a text blob is created | lines 553–611 |
| "Saving next to original" | A new entry is unshifted into an in-memory JS array | lines 1179, 1212 |
| "Download" | Browser `a.download` of a client-side Blob | lines 613–625 |
| Progress bar | `setTimeout` at 150 ms / 340 ms with hard-coded 25/75/100 % | lines 1148–1192 |
| "Copy Path" | Writes fabricated `/Users/demo/Workspace/<name>` strings to the clipboard | lines 1223–1230 |
| Real file upload | `<input type="file">` reads `File` objects into the same in-memory array | lines 1319–1340 |

**Conclusion (OBSERVED):** the frontend is a self-contained interactive *demonstration* of the intended UX. It does not read, convert, or write any real user file, and it does not require a Rust backend to appear functional.

### Documented-but-nonexistent frontend reference

Line 376 references `src-tauri/src/os_drag_interceptor.rs` as the location of the drag interceptor. **That file does not exist.** The logic lives in `main.rs` as stubs.

---

## 6. Configuration Inventory

| File | Lines | Purpose | State | Evidence class |
|---|---|---|---|---|
| `src-tauri/Cargo.toml` | 81 | Package + dependency manifest | Present; 33 declared direct deps; most unused | OBSERVED |
| `src-tauri/Cargo.lock` | 7,392 | Resolved dependency graph | Present; 704 packages | OBSERVED |
| `src-tauri/build.rs` | 3 | Build script | **Incomplete** — no `tauri_build::build()` | OBSERVED |
| `src-tauri/tauri.conf.json` | 39 | Tauri v2 config | Syntactically v2-shaped; never consumed | OBSERVED |
| `src-tauri/capabilities/default.json` | 15 | Tauri v2 capability set | Present; `$schema` points at a nonexistent file | OBSERVED |
| `src-tauri/.taurignore` | 2 | Tauri CLI ignore list | References `build/`, `src/generated/*.rs`, `deny.toml`, **none of which exist** | OBSERVED |
| `.gitignore` | 1 | Ignores `src-tauri/target/` | Present and effective | OBSERVED |

### Configuration defects (all OBSERVED, none modified)

1. **`build.rs` never invokes Tauri's build script.**
   Content is only:
   ```rust
   fn main() {
       println!("cargo:rerun-if-changed=tauri.conf.json");
   }
   ```
   A Tauri v2 application requires `tauri_build::build()`. Consequences: no `gen/schemas/` generation, no capability validation, no `OUT_DIR` context generation, and no bundle-resource wiring.

2. **`Cargo.toml` declares no `[build-dependencies]` section.** `tauri-build` is absent from the manifest. The `tauri-build` entry at `Cargo.lock:5477` is a dependency of the `tauri` crate itself (see the `tauri` package dependency list beginning at `Cargo.lock:5426`), **not** of `tangerine-rs`. The local package's own dependency list (`Cargo.lock:5312–5344`) contains no `tauri-build`.

3. **`tauri.conf.json` is inert.** Because no `tauri::generate_context!` exists, the configuration is never read. Declaring two windows (`main`, `radial-hud`) has no runtime effect.

4. **No bundle icon is configured, and no icons exist.** `tauri.conf.json` has no `bundle.icon` key; `src-tauri/icons/` does not exist. Tauri bundling requires icon assets.

5. **`bundle.targets` lists foreign-platform targets.**
   ```json
   "targets": ["dmg", "app", "msi", "nsis", "deb", "appimage"]
   ```
   `msi`, `nsis`, `deb`, and `appimage` are not buildable on a macOS host. This will not produce a clean macOS bundle build.

6. **No `security.csp` configured.** Combined with `withGlobalTauri: true` and remote CDN scripts, the webview has no content-security restriction.

7. **`capabilities/default.json` `$schema` is `../gen/schemas/desktop-schema.json`.** `src-tauri/gen/` does not exist. Under a correct `tauri_build::build()` this would be generated; today it is a dangling reference.

8. **No entitlements file, no `Info.plist` overrides, no App Sandbox configuration, no Hardened Runtime configuration.** None of the macOS security posture required by PRD §6 exists.

9. **`.taurignore` lists nonexistent paths** (`build/`, `src/generated/*.rs`, `deny.toml`) — scaffold residue.

---

## 7. Dependency Inventory

**Declared direct dependencies:** 33 (plus 3 platform-specific blocks).
**Resolved transitive packages in `Cargo.lock`:** 704.

### Verified usage of each declared direct dependency

Search performed across all Rust source in `src-tauri/src/` (only `main.rs`). "Used" means an actual crate-path reference, not a string literal or comment.

| Dependency | Declared version | Referenced in code | Verdict |
|---|---|---|---|
| `tauri` | 2.1 (→ 2.12.5) | **No** | Unused |
| `serde` | 1.0 | Yes (`use serde::{Deserialize, Serialize}`) | Used |
| `serde_json` | 1.0 | **No** | Unused |
| `tokio` | 1.41 | **No** | Unused |
| `rayon` | 1.10 | Yes (`par_iter`) | Used |
| `crossbeam-channel` | 0.5 | **No** | Unused |
| `infer` | 0.16 | **No** | Unused |
| `mime_guess` | 2.0 | **No** | Unused |
| `tempfile` | 3.13 | Yes | Used |
| `anyhow` | 1.0 | Yes | Used |
| `thiserror` | 1.0 | **No** | Unused |
| `image` | 0.25 | Yes (`image::open`, `ImageFormat`) | Used |
| `fast_image_resize` | 4.2 | **No** | Unused |
| `webp` | 0.3 | Yes (`webp::Encoder`) | Used |
| `little_exif` | 0.5 | **No** | Unused |
| `rqrr` | 0.8 | **No** | Unused |
| `lopdf` | 0.34 | **No** | Unused |
| `printpdf` | 0.7 | **No** | Unused |
| `pulldown-cmark` | 0.12 | **No** | Unused |
| `calamine` | 0.26 | **No** | Unused |
| `rust_xlsxwriter` | 0.79 | **No** | Unused |
| `csv` | 1.3 | **No** (only `"csv"` extension strings) | Unused |
| `zip` | 2.2 | **No** (only `"zip"` extension strings) | Unused |
| `tar` | 0.4 | **No** (only `"tar"` extension strings) | Unused |
| `flate2` | 1.0 | **No** | Unused |
| `sevenz-rust` | 0.6 | **No** | Unused |
| `lofty` | 0.21 | **No** | Unused |
| `symphonia` | 0.5 | **No** | Unused |
| `hound` | 3.5 | **No** | Unused |
| `ort` | 2.0.0-rc.8 (optional) | **No** | Unused; feature not default |
| `arboard` | 3.4 | Yes | Used |
| `open` | 5.3 | **No** (the `open` hits are `image::open` and `Command::new("open")`) | Unused |
| `core-graphics` (macOS) | 0.24 | **No** | Unused |
| `objc2` (macOS) | 0.5 | **No** | Unused |
| `objc2-foundation` (macOS) | 0.2 | **No** | Unused |
| `objc2-app-kit` (macOS) | 0.2 | **No** | Unused |
| `windows` (Windows) | 0.58 | Not applicable on host; not referenced | Unused |
| `x11rb`, `ashpd`, `smithay-client-toolkit` (Linux) | — | Not applicable on host; not referenced | Unused |

**Used: 8 of 33 direct dependencies.** 25 declared dependencies have zero code references.

### Notable resolved versions

| Crate | Resolved | Note |
|---|---|---|
| `tauri` | 2.12.5 | Semver-compatible with `"2.1"` |
| `tauri-build` | 2.7.4 | Present in lock as a dep of `tauri`, not of this crate |
| `objc2` | **0.5.3 and 0.6.5** | Two majors compiled; project pins 0.5, Tauri uses 0.6 |
| `objc2-app-kit` | **0.2.2 and 0.3.2** | Same duplication |
| `objc2-foundation` | **0.2.2 and 0.3.2** | Same duplication |
| `core-graphics` | **0.24.0 and 0.25.0** | Same duplication |
| `image` | 0.25.10 | Feature set limited to jpeg/png/webp/tiff/bmp/gif/avif |
| `webp` | 0.3.1 | Wraps `libwebp-sys` 0.9.6 |
| `libwebp-sys` | 0.9.6 | **Native C** — vendors libwebp, compiled by `cc` |
| `zstd-sys` | 2.1.2 | Native C |
| `bzip2-sys` | 0.1.13 | Native C |
| `lzma-sys` | 0.1.20 | Native C |
| `ort` / `ort-sys` | 2.0.0-rc.15 | Locked though optional and unused; `ort-sys` may download prebuilt binaries at build time if the feature is enabled |
| `printpdf` | 0.7.0 | Locked though unused |

### Native-code surface

Several dependencies compile C via `cc` (vendored): `libwebp-sys`, `zstd-sys`, `bzip2-sys`, `lzma-sys`. On ARM64 these compile from vendored source with the local clang and are generally reliable, but they lengthen build time and require the Command Line Tools toolchain (present).

---

## 8. Test Inventory

| Expected | Observed | Status |
|---|---|---|
| Rust unit tests (`#[test]`) | None | **Absent** |
| Rust integration tests (`tests/`) | Directory does not exist | **Absent** |
| Test modules (`#[cfg(test)] mod tests`) | None | **Absent** |
| Frontend tests | None | **Absent** |
| Conversion fixtures / sample media | None | **Absent** |
| Mock platform adapters | None | **Absent** |
| Benchmark harness | None | **Absent** |
| CI/CD workflows | No `.github/` directory | **Absent** |
| `deny.toml` / `rust-toolchain.toml` | Neither exists | **Absent** |
| `LICENSE` file | Does not exist (though `Cargo.toml` declares `license = "MIT"`) | **Absent** |

**Verification method:** repository-wide content search for `#[test]`, `#[cfg(test)]`, and `mod tests` across `src-tauri/src/` returned no matches; filesystem inspection confirmed the absence of the other items.

**Total automated test coverage: zero.**

---

## 9. Build Artifacts Present On Disk

`src-tauri/target/` exists (2.9 GiB, git-ignored). Findings:

| Observation | Evidence class |
|---|---|
| Fingerprint directories exist for ~250 third-party crates, including `tauri`, `wry`, `tao`, `tauri-runtime-wry`, `objc2`, `swift-rs`, `tray-icon`, `muda`, `window-vibrancy` | OBSERVED |
| `target/debug/build/tangerine-rs-*/output` contains only `cargo:rerun-if-changed=tauri.conf.json` | OBSERVED |
| Build-script fingerprints exist for `tangerine-rs` (`build-script-build-script-build`) | OBSERVED |
| **No final binary** at `target/debug/tangerine-rs` | OBSERVED |
| **No `target/release/` directory at all** | OBSERVED |
| One `tangerine-rs` fingerprint directory (`tangerine-rs-3e82c50f77bd7f92`) is **empty** | OBSERVED |
| No bundle output (`*.app`, `*.dmg`) anywhere | OBSERVED |

**Interpretation (INFERRED, not verified):** a `cargo build` was attempted and successfully compiled the third-party dependency graph, but the `tangerine-rs` crate itself has no successful compilation artifact. The build most plausibly failed or was interrupted at or before linking. **This audit did not run any build and does not assert a specific compiler error.**

---

## 10. Missing Expected Components

| Component | Expected because | Present? |
|---|---|---|
| `tauri_build::build()` call in `build.rs` | Mandatory for Tauri v2 | **No** |
| `[build-dependencies] tauri-build` in `Cargo.toml` | Mandatory for Tauri v2 | **No** |
| `tauri::Builder` / `generate_context!` / `invoke_handler` | Mandatory to launch a Tauri app | **No** |
| `#[tauri::command]` on `handle_execute_slice_action` | Frontend invokes it | **No** |
| `src-tauri/icons/` and `bundle.icon` | Required for `.app` / `.dmg` | **No** |
| `src-tauri/gen/schemas/` | Referenced by `capabilities/default.json` | **No** |
| macOS entitlements / `Info.plist` overrides | PRD §6 network prohibition; Hardened Runtime | **No** |
| `Info.plist` usage descriptions (Accessibility / Input Monitoring) | Needed for `CGEventTap` | **No** |
| Tray icon construction code | PRD §2.1 menu-bar residency; `tray-icon` feature enabled | **No** |
| Activation-policy (accessory) configuration | Menu-bar-only app behaviour | **No** |
| Any native drag interception code | Core product premise | **No** |
| Any video / audio / PDF / document / archive processing | PRD §3.2, §3.3 | **No** |
| Structured logging | PRD observability; diagnostics | **No** |
| `LICENSE` | MIT declared in manifest | **No** |
| Tests, CI, fixtures | Engineering baseline | **No** |

---

## 11. Potentially Sensitive Files (contents NOT exposed)

| Path | Why flagged | Handling |
|---|---|---|
| `.git/` | Full repository history and object store | Not dumped. Only metadata read (`log`, `status`, `branch`, `remote`). |
| `src-tauri/target/` | May embed absolute local paths in fingerprints and dep-info | Not dumped; only directory-level listing and two small build-script output files read. |
| `.gitignore` | Benign | Read in full (1 line). |
| Git remote URL | Contains a GitHub account name (`wardanaa`) | Recorded because it is provenance-relevant; contains no secret or token. |

**No `.env`, `.env.*`, credential file, private key, keystore, or token file was found anywhere in the tracked or untracked tree.** No secret values are reproduced in any Phase 0 artifact.

---

## 12. Repository Classification

Based on the evidence in this inventory, the repository is classified as:

> **A single-session documentation-plus-scaffold repository containing a fully interactive frontend UX prototype and a non-integrated Rust skeleton. It is not a working application, not a partial implementation of the product, and not a buildable Tauri app.**

Supporting evidence, in order of weight:

1. The Rust binary never references the `tauri` crate; no window can ever be created (OBSERVED).
2. All three OS drag interceptors are stubs returning empty results (OBSERVED).
3. `build.rs` omits `tauri_build::build()`; `tauri-build` is not a build dependency (OBSERVED).
4. The frontend implements the full UX against synthetic in-memory data with no filesystem access (OBSERVED).
5. 25 of 33 declared dependencies are never referenced (OBSERVED).
6. Zero tests, zero CI, zero fixtures (OBSERVED).
7. Four commits in twenty minutes; three are chore commits (OBSERVED).
8. No prior successful compilation artifact for the crate itself (OBSERVED); build failure inferred but unproven (INFERRED).

### Repository inventory summary table (required format)

| Component | Expected | Observed | Status | Evidence |
|---|---|---|---|---|
| Rust backend | Yes | 1 file, 783 lines, 6 conceptual sections | **Present but not integrated** | `src-tauri/src/main.rs` |
| Tauri configuration | Yes | `tauri.conf.json` (39 lines), 2 windows declared | **Present but inert** | `src-tauri/tauri.conf.json`; no `generate_context!` in `main.rs` |
| Tauri build integration | Yes | `build.rs` without `tauri_build::build()`; no `[build-dependencies]` | **Missing** | `src-tauri/build.rs:1-3`; `Cargo.toml:8-77` |
| Radial HUD frontend | Yes | SVG annular-slice wheel, hit-testing, hover, 3 modes | **Present and interactive (demo data)** | `ui/index.html:239-260, 877-953, 1052-1078` |
| Frontend ↔ backend IPC | Yes | Frontend calls `execute_slice_action`; backend registers no commands | **Broken / unregistered** | `ui/index.html:1106`; no `#[tauri::command]` in `main.rs` |
| Native macOS integration | Required | All interceptors stubbed; `objc2`/`core-graphics` unused | **Absent** | `main.rs:387-405`; zero crate references |
| File conversion engine | Required | Image-only; 2 working functions | **Partial (images only)** | `main.rs:459-564` |
| File type detection | Required | Extension-only match; `infer` unused | **Partial (no magic bytes)** | `main.rs:146-172` |
| System actions (6) | Required | Copy Path + Terminal real; Float in-memory; Copy/Move/Share empty | **Partial (2 of 6)** | `main.rs:573-658` |
| Automated tests | Desirable | None | **Absent** | No `#[test]`, no `tests/` |
| CI/CD | Desirable | None | **Absent** | No `.github/` |
| Bundle assets (icons) | Required for `.app`/`.dmg` | None | **Absent** | No `src-tauri/icons/`, no `bundle.icon` |
| macOS entitlements | Required for shipping | None | **Absent** | No `.entitlements`, no `Info.plist` |
| LICENSE | Required to match manifest | None | **Absent** | No `LICENSE` file |

---

*End of Artifact 1.*
