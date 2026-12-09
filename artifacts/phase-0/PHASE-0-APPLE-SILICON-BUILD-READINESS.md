# PHASE 0 — Artifact 6: Apple Silicon Build Readiness

**Project:** Tangerine-RS
**Artifact ID:** A6
**Audit mode:** Read-only
**Audit date:** 2026-10-23
**Target:** MacBook Air M2 class, `aarch64-apple-darwin`, macOS 15.6.1

> **Explicit non-claim:** no compilation was performed in Phase 0. Nothing in this document asserts that the project builds, or that any specific compiler error occurs. Every build outcome below is a **forecast** (INFERRED), not an observation.

---

## 1. Local Toolchain Inventory

| Component | Observed | Required | Status |
|---|---|---|---|
| CPU architecture | `arm64` | `aarch64-apple-darwin` | ✅ Match |
| OS | macOS 15.6.1 (24G90) | macOS 11+ for Tauri v2; 13+ recommended | ✅ Satisfied |
| CPU cores | 8 | — | ✅ Adequate |
| RAM | 16 GiB | 8 GiB minimum for Rust builds | ✅ Adequate |
| Free disk | **~6.5 GiB** (228 GiB total, 97% used) | ~15–25 GiB for a 704-package release build + bundle | ⚠️ **INSUFFICIENT** |
| Existing `target/` | 2.9 GiB | — | ⚠️ Consumes remaining budget |
| Xcode Command Line Tools | `/Library/Developer/CommandLineTools` | Required for `cc`, linker, frameworks | ✅ Present |
| Full Xcode | **Not installed** (CLT path only) | Not strictly required for Tauri; may be needed for some signing workflows | ⚠️ Note |
| clang | `/Library/Developer/CommandLineTools/usr/bin/clang` | Required for native C deps | ✅ Present |
| rustc | 1.99.1 (2026-10-13) | ≥ 1.77 for Tauri v2; ≥ 1.80 per README | ✅ Satisfied |
| cargo | 1.99.1 | — | ✅ |
| rustup host | `aarch64-apple-darwin` | — | ✅ Native, no Rosetta |
| Installed targets | `aarch64-apple-darwin` only | Only this target is needed | ✅ Adequate |
| Active toolchain | `stable-aarch64-apple-darwin` | — | ✅ |
| Tauri CLI | 2.12.4 | v2.x | ✅ Present, and matches `tauri` 2.12.5 closely |
| Homebrew | 7.0.10 at `/opt/homebrew` | Optional | ✅ Present |
| ffmpeg / ffprobe | `/opt/homebrew/bin/ffmpeg`, `/opt/homebrew/bin/ffprobe` | Not currently a dependency; would be needed for video | ✅ Present (unused) |
| Node / npm | v22.23.4 | Not needed — no frontend build step | ✅ Adequate |

### 1.1 Toolchain verdict

**The toolchain is in good shape.** Native ARM64 Rust, working clang, Tauri CLI 2.12.4 already installed, and ffmpeg present for future media work. No Rosetta, no cross-compilation, no missing compiler.

**The one hard blocker is disk space.** This is a provisioning problem, not a technical one, but it will stop Phase 2 cold if unaddressed.

### 1.2 Disk space arithmetic (INFERRED)

| Item | Estimated size |
|---|---|
| Existing `src-tauri/target/` | 2.9 GiB (measured) |
| Clean rebuild of 704 packages (debug) | ~3–5 GiB |
| Release build (optimised, separate profile) | ~3–6 GiB |
| macOS `.app` bundle | ~50–150 MB |
| `.dmg` | ~50–100 MB |
| Incremental artefacts | ~1–2 GiB |
| **Total additional need** | **~8–14 GiB** |
| **Available** | **~6.5 GiB** |

**Conclusion:** a release build plus bundling will very likely fail with `No space left on device`. Phase 1 must free space before Phase 2 begins.

### 1.3 Full Xcode note

Only Command Line Tools are installed. This is sufficient for compiling Rust and C dependencies and for linking macOS frameworks. It becomes a consideration only for:
- `codesign` with certain entitlements workflows,
- `notarytool` submission (works with CLT, but some teams prefer full Xcode),
- Instruments-based profiling.

**Not a Phase 2 blocker.** Should be flagged for Phase 6 (packaging/distribution).

---

## 2. Compilation Target Compatibility

| Question | Assessment | Status |
|---|---|---|
| Is the host architecture the same as the target? | Yes — `arm64` host, `aarch64-apple-darwin` target | OBSERVED |
| Is cross-compilation required? | No | OBSERVED |
| Is Rosetta 2 required? | No | INFERRED |
| Are all declared dependencies available for ARM64? | All are crates.io crates with no arch-specific pinning identified; C deps vendor sources | INFERRED |
| Are there any x86_64-only binary blobs? | None identified in `Cargo.lock` | OBSERVED |
| Does the project declare an MSRV? | **No** — `Cargo.toml` has no `rust-version` field | OBSERVED |
| Does any dependency require a newer rustc than 1.99.1? | Unlikely (1.99.1 is far ahead of current ecosystem MSRVs) | INFERRED |

### 2.1 Rust edition and MSRV

- Edition: `2021` — supported by rustc 1.99.1.
- MSRV: **undeclared**. The README claims `rustup >= 1.80` (`README.md:25`) but the manifest does not encode it.

**Recommendation:** add `rust-version = "1.77"` (Tauri v2's MSRV) or the actual tested minimum to `Cargo.toml`. Undeclared MSRVs cause silent breakage when CI or contributors use older toolchains.

### 2.2 Conditional compilation boundaries

The manifest has three target-specific dependency blocks:

| Block | Crates | Referenced in code? |
|---|---|---|
| `cfg(target_os = "macos")` | `core-graphics`, `objc2`, `objc2-foundation`, `objc2-app-kit` | **No** |
| `cfg(target_os = "windows")` | `windows` (6 features) | Not applicable on host |
| `cfg(target_os = "linux")` | `x11rb`, `ashpd`, `smithay-client-toolkit` | Not applicable on host |

Corresponding source: `main.rs:387-453` has three `#[cfg(target_os = ...)]` gated structs and impls.

**On this host**, only the macOS block compiles. The Windows and Linux dependency blocks are excluded by cargo's target filtering, so their crates are not built.

**Critical observation:** the macOS crates **are** compiled (they are in the target-specific block and the host matches) but **are never referenced**. They contribute compile time and binary weight for zero functionality. Their presence in the existing build tree fingerprints confirms they compiled successfully on this host at some point.

### 2.3 Potential Rust compiler issues (forecast, INFERRED)

| Risk | Likelihood | Note |
|---|---|---|
| Edition 2021 accepted | None | Standard |
| Deprecated API use | **Low** | Code uses `Path`, `PathBuf`, `Command`, `Mutex` — all stable and non-deprecated |
| `image` 0.25 API drift | **Low** | `image::open`, `ImageFormat::from_extension`, `save_with_format` are current 0.25 APIs (verified against crate source) |
| `webp` 0.3 API | **Low** | `Encoder::from_rgba(...).encode(f32)` verified against crate source |
| `tempfile` API | **Low** | `Builder::tempfile_in`, `persist` verified against crate source |
| Trait object lifetime issues | **Low** | `Arc<dyn Fn(...) + Send + Sync>` is well-formed |
| Unused-variable warnings | **Certain** | `_on_trigger`, `cached_hover_files` — warnings only |
| Unused-import warnings | **Certain** | Several crates imported but unused paths | 
| `dead_code` warnings | **Certain** | `handle_execute_slice_action` and others | 

**Warnings will be numerous; none appear to be errors.**

---

## 3. Expected Build Prerequisites

Ordered by criticality. Each is a Phase 1 or Phase 2 action.

| # | Prerequisite | Current | Blocks |
|---|---|---|---|
| P-01 | Free ≥ 10 GiB disk space | ❌ 6.5 GiB free | Phase 2 build |
| P-02 | Add `[build-dependencies] tauri-build` | ❌ Absent | Tauri codegen, `generate_context!` |
| P-03 | Call `tauri_build::build()` in `build.rs` | ❌ Absent | Everything Tauri |
| P-04 | Add `tauri::Builder` + `generate_context!` + `.run()` | ❌ Absent | Launch |
| P-05 | Create `src-tauri/icons/` (at minimum `icon.icns`, `32x32.png`, `128x128.png`, `128x128@2x.png`) | ❌ Absent | Bundling |
| P-06 | Add `bundle.icon` array to `tauri.conf.json` | ❌ Absent | Bundling |
| P-07 | Restrict `bundle.targets` to `["app","dmg"]` for macOS | ❌ Lists 4 foreign targets | Clean bundling |
| P-08 | Resolve `capabilities/default.json` `$schema` (auto-fixed by P-03) | ❌ Dangling | Schema validation |
| P-09 | Trim or justify 25 unused dependencies | ❌ Present | Build time, clarity |
| P-10 | Align `objc2`/`core-graphics` versions with Tauri's | ❌ Duplicated majors | Native code (Phase 3) |
| P-11 | Add `LICENSE` file | ❌ Absent | Distribution |
| P-12 | Add CSP and vendor frontend assets | ❌ CDN-dependent | Offline claim, Phase 4 |

### 3.1 Minimum viable change set for a first successful build

To get from "cannot build a Tauri app" to "window opens", only these are strictly required:

1. `Cargo.toml`: add
   ```toml
   [build-dependencies]
   tauri-build = { version = "2", features = [] }
   ```
2. `build.rs`: replace body with `tauri_build::build();`
3. `main.rs`: replace the demo `main()` with a `tauri::Builder` using `tauri::generate_context!()`.
4. Free disk space.

Icons and bundle targets matter for `cargo tauri build`, not for `cargo tauri dev`. A dev-mode window can appear before icons exist.

**This is a four-item change set. It is small.** The project is closer to "launches" than the gap analysis might suggest — the distance is in *functionality*, not in *buildability*.

---

## 4. Native Dependency Risks

### 4.1 Native C dependencies (present, used transitively)

| Crate | Vendored C source | Build tool | ARM64 risk | Mitigation |
|---|---|---|---|---|
| `libwebp-sys` 0.9.6 | libwebp | `cc` + clang | **Low** — builds from source; fingerprints exist in the build tree indicating prior success | None needed |
| `zstd-sys` 2.1.2 | zstd | `cc` | **Low** — same | None |
| `bzip2-sys` 0.1.13 | bzip2 | `cc` | **Low** — same | None |
| `lzma-sys` 0.1.20 | xz/lzma | `cc` | **Low** — same | None |

**Evidence of prior success (OBSERVED):** the existing build tree contains populated `out/` directories for all four:
```
target/debug/build/libwebp-sys-1756c9201a900807/out
target/debug/build/zstd-sys-c7c68bc142407629/out
target/debug/build/bzip2-sys-6ac94db62ec9246e/out
target/debug/build/lzma-sys-2ec3e4ae91dba7f7/out
```
This is strong (though indirect) evidence that these compile on this ARM64 host.

### 4.2 Frameworks and system libraries

| Framework | Needed by | Status |
|---|---|---|
| Cocoa / AppKit | Tauri (`tao`), and future drag work | Provided by macOS SDK via CLT |
| WebKit | `wry` (Tauri's webview) | Provided by macOS |
| Core Graphics | Future `CGEventTap` work | Provided by macOS |
| Security.framework | `arboard`, Tauri | Provided by macOS |
| Metal / QuartzCore | `wry` compositing | Provided by macOS |

**No external framework installation is required on macOS.** This is a genuine advantage over the Linux path (which needs WebKitGTK, appindicator, and more).

### 4.3 Dependencies declared in the PRD but absent from the manifest

The PRD's §4.3 library table lists a technical stack. Twelve of those crates are **not dependencies**:

| PRD-named crate | In `Cargo.toml`? | In `Cargo.lock`? | Would be needed for |
|---|---|---|---|
| `ffmpeg-next` | ❌ | ❌ | All video/audio transcoding |
| `unrar` | ❌ | ❌ | RAR extraction |
| `libheif-rs` | ❌ | ❌ | HEIC decode/encode |
| `mozjpeg-sys` | ❌ | ❌ | Target-size JPEG compression |
| `oxipng` | ❌ | ❌ | PNG optimisation |
| `kamadak-exif` | ❌ | ❌ | EXIF read/write |
| `resvg` | ❌ | ❌ | SVG rendering |
| `pdfium-render` | ❌ | ❌ | PDF → image rendering |
| `docx-rs` | ❌ | ❌ | DOCX generation |
| `epub` | ❌ | ❌ | EPUB handling |
| `notify` | ❌ | ❌ | Filesystem watching |
| `trash` | ❌ | ❌ | Move-to-trash semantics |

**Assessment:** the PRD describes a stack that has not been adopted. `PRD.md:160-172` should be read as "proposed", not "used". This matters for build readiness because each of these adds its own native-compilation burden:

- `ffmpeg-next` requires **FFmpeg development libraries** (`libavcodec`, `libavformat`, `libavutil`, …) discoverable via `pkg-config`. Homebrew ffmpeg is installed, but the `-dev` linkage story on macOS via Homebrew can be fragile, and version drift between Homebrew's ffmpeg and `ffmpeg-next`'s expected API is a common failure. **This is the single largest future native-dependency risk.**
- `libheif-rs` requires **libheif** (`brew install libheif`), plus its codec dependencies.
- `pdfium-render` requires a **prebuilt PDFium binary** — commonly distributed as platform-specific shared libraries. On ARM64 macOS this must be sourced carefully, and it introduces a **binary-blob supply-chain concern**.
- `ort` (already declared, optional) may **download prebuilt ONNX Runtime binaries** at build time. This is a reproducibility and supply-chain issue and must be reviewed before the `local-ai-redact` feature is ever enabled.

### 4.4 Architecture mismatch risk

| Scenario | Risk |
|---|---|
| Homebrew ffmpeg is ARM64 (`/opt/homebrew`) | ✅ Correct architecture |
| Homebrew on `/usr/local` (Intel prefix) | ⚠️ Would be x86_64 — would fail to link against ARM64 Rust |
| Prebuilt PDFium downloaded for x86_64 | ⚠️ Link failure |
| Prebuilt ONNX Runtime for wrong arch | ⚠️ Link failure or runtime crash |

**Observed:** Homebrew is at `/opt/homebrew`, which is the **ARM64 prefix**. This is correct. No `/usr/local` Intel Homebrew was detected in the checks performed.

**Recommendation for Phase 5+:** prefer **bundled static FFmpeg sidecars** over `ffmpeg-next` + Homebrew linkage. A sidecar is architecture-explicit, version-pinned, and avoids the pkg-config discovery problem entirely. It also matches the PRD's own "bundled as sidecar" option (`PRD.md:158`).

---

## 5. Potential Configuration Failures

Forecast only. **None of these has been observed as an actual error**, because no build was run.

| # | Forecast failure | Trigger | Likelihood | Confidence |
|---|---|---|---|---|
| F-01 | `generate_context!` cannot find generated context | `build.rs` does not call `tauri_build::build()` | **Certain** if `tauri::Builder` is added without fixing `build.rs` | INFERRED |
| F-02 | `tauri_build` unresolved in `build.rs` | `[build-dependencies]` absent | **Certain** if P-03 is applied without P-02 | INFERRED |
| F-03 | Bundle build fails: missing icons | No `bundle.icon`, no `src-tauri/icons/` | **High** for `cargo tauri build` | INFERRED |
| F-04 | Bundle build fails on foreign targets | `targets` includes `msi`/`nsis`/`deb`/`appimage` on macOS | **High** | INFERRED |
| F-05 | Capability schema validation warning/error | `$schema` points at nonexistent `../gen/schemas/desktop-schema.json` | **Medium** (may be a warning, not an error) | INFERRED |
| F-06 | `No space left on device` | 6.5 GiB free vs 8–14 GiB needed | **High** | INFERRED |
| F-07 | Unused-dependency compile time | 704 packages, 25 unused direct deps | **Certain** (slow, not failing) | INFERRED |
| F-08 | Linker warnings from duplicate `objc2` majors | 0.5.3 and 0.6.5 both compiled | **Low** (linker handles it; type errors only if mixed in code) | INFERRED |
| F-09 | `ort-sys` build-time download if feature enabled | `local-ai-redact` feature | **None** — feature not default | INFERRED |
| F-10 | Transparent window fails to render | `macOSPrivateApi: true` required and set | **Low** — correctly configured | INFERRED |
| F-11 | Frontend loads unstyled in an offline dev environment | Tailwind + fonts from CDN | **Certain** without network | INFERRED |
| F-12 | `withGlobalTauri` blocked by future CSP addition | `withGlobalTauri: true` currently | **Medium** if CSP added carelessly | INFERRED |

### 5.1 F-01 and F-02 are the important ones

These two are the *only* forecast failures that block the very first `cargo build` of a Tauri-integrated binary. Everything else blocks later stages (bundling, distribution, offline behaviour).

Both are fixed by the four-item change set in §3.1.

---

## 6. Missing Requirements

| Requirement | Status | Consequence |
|---|---|---|
| Bundle icon assets | **Missing** | No `.app`/`.dmg` |
| `bundle.icon` config key | **Missing** | Bundler has no icon to embed |
| macOS entitlements file | **Missing** | Cannot enable Hardened Runtime, App Sandbox, or network-client denial |
| `Info.plist` usage descriptions (`NSAccessibilityUsageDescription`, etc.) | **Missing** | Permission prompts would lack explanatory text |
| `LICENSE` | **Missing** | Manifest declares MIT with no license text |
| `rust-version` (MSRV) | **Missing** | Undeclared minimum toolchain |
| CSP | **Missing** | Unrestricted webview |
| Vendored frontend assets | **Missing** | Network required to render |
| Signing identity / notarisation config | **Missing** | Cannot distribute outside the developer's machine |
| CI configuration | **Missing** | No automated verification |
| `.cargo/config.toml` | Not present (not required) | — |
| `rust-toolchain.toml` | Not present (not required) | Toolchain version unpinned |
| `deny.toml` | Not present (referenced by `.taurignore`) | No license/advisory policy |

---

## 7. Recommended Phase 1 Provisioning Steps

**Phase 1 objective:** prepare the environment so that Phase 2 can compile and launch without environmental surprises. No source changes in Phase 1 except where noted.

| Step | Action | Verification | Mutating? |
|---|---|---|---|
| 1.1 | Free disk space: remove `src-tauri/target/` (it is git-ignored and regenerable), or move it to external storage | `df -h .` shows ≥ 15 GiB free | **Yes — destructive to build cache only, not to source** |
| 1.2 | Confirm `cargo tauri --version` is ≥ 2.x | Output shows 2.12.4 | No |
| 1.3 | Confirm `rustc --version` ≥ 1.77 | Output shows 1.99.1 | No |
| 1.4 | Confirm `xcode-select -p` returns a CLT or Xcode path | Output present | No |
| 1.5 | Verify `pkg-config` availability for future native deps | `which pkg-config` | No |
| 1.6 | Inventory Homebrew native libs that will be needed later (`ffmpeg`, `libheif`) | `brew list --versions ffmpeg libheif` | No |
| 1.7 | Decide the MSRV and record it in `Cargo.toml` as `rust-version` | Manifest field present | **Yes — manifest edit, Phase 2 scope** |
| 1.8 | Add `LICENSE` (MIT text matching the declared license) | File exists | **Yes — new file** |
| 1.9 | Correct the PRD's tool count (26 vs 32) and conversion-count claim (275) | PRD updated | **Yes — doc edit** |
| 1.10 | Decide the modifier remapping (⌘ collision with Finder move) | Written decision recorded | No (decision only) |
| 1.11 | Decide distribution channel (direct `.dmg` vs Mac App Store) — this determines the entitlement strategy | Written decision recorded | No |

**Note on 1.1:** deleting `src-tauri/target/` is the only destructive action recommended anywhere in Phase 0–1. It is safe because (a) it is git-ignored, (b) it contains no source, and (c) it is fully regenerable. It nonetheless requires explicit user approval before execution.

**Note on 1.7–1.9:** these touch tracked files and therefore belong to Phase 2 in a strict reading. They are listed here because they are decisions, not code, and are best settled before the first build.

---

## 8. Recommended Phase 2 Build Validation Sequence

A staged sequence. Each stage has a single question and a clear pass condition. **Stop at the first failure and diagnose before continuing.**

| Stage | Action | Question answered | Pass condition | Expected first failure |
|---|---|---|---|---|
| 2.0 | `git status` snapshot; create a working branch | — | Clean tree, branch created | — |
| 2.1 | Apply the four-item minimum change set (§3.1) | — | Files edited, compiles conceptually | — |
| 2.2 | `cargo check --message-format=short` in `src-tauri/` | Does the crate type-check? | Exit 0 | F-01/F-02 if `build.rs` not fixed |
| 2.3 | `cargo build` (debug) | Does it link into a binary? | Binary exists at `target/debug/tangerine-rs` | F-06 (disk), F-08 (linker) |
| 2.4 | `cargo tauri dev` | Does a window appear? | Window opens; frontend loads | F-05 (capabilities), F-11 (CDN) |
| 2.5 | Inspect the window: is it styled? | Is Tailwind loading? | Yes, if network available | F-11 |
| 2.6 | Verify the `radial-hud` window can be shown via a temporary command | Does the HUD window instantiate? | Window becomes visible | Window label mismatch |
| 2.7 | Add `src-tauri/icons/` and `bundle.icon` | — | Files exist | — |
| 2.8 | `cargo tauri build --target aarch64-apple-darwin` | Does bundling work? | `.app` produced | F-03, F-04 |
| 2.9 | Launch the `.app` from Finder | Does the bundle run? | App launches | Signing/Gatekeeper |
| 2.10 | Run `cargo test` | Are there tests to run? | 0 tests run (expected — none exist) | — |
| 2.11 | Run `cargo clippy` | What is the lint baseline? | Record warning count | — |
| 2.12 | Add first unit tests (`WheelResolver`, output naming) | — | Tests pass | — |

### 8.1 Stage gates

| Gate | Between | Condition to proceed |
|---|---|---|
| **G-2a** | 2.2 → 2.3 | `cargo check` exits 0 |
| **G-2b** | 2.4 → 2.6 | A window renders with the frontend loaded |
| **G-2c** | 2.8 → 2.9 | `.app` bundle is produced |
| **G-2d** | Phase 2 → Phase 3 | Dev mode launches reliably; HUD window can be shown programmatically |

### 8.2 Rollback considerations

| Action | Reversibility |
|---|---|
| Removing `target/` | Fully regenerable |
| Adding `[build-dependencies]` | Revert manifest, revert `build.rs` |
| Replacing `main()` | The demo `main()` should be preserved in a comment or a `#[cfg(feature = "demo")]` block for reference |
| Adding icons | Delete the directory |
| Trimming dependencies | Revert `Cargo.toml`; `Cargo.lock` regenerates |
| Changing bundle targets | Revert one JSON line |

**All Phase 2 changes are trivially reversible via Git.** No destructive or irreversible action is required.

### 8.3 What Phase 2 must NOT attempt

- Native drag interception (Phase 3).
- Conversion work beyond what exists (Phase 5).
- Multi-window UI architecture (Phase 4).
- Windows/Linux anything (deferred).
- Distribution signing/notarisation (Phase 6).

Phase 2's only goal is: **a window opens and the frontend renders, reproducibly.**

---

## 9. Build Readiness Matrix

Required format. Every row is a forecast; none is a verified build outcome.

| Dependency / Component | Required Version or Constraint | Locally Observed | ARM64 Risk | Required Action | Target Phase |
|---|---|---|---|---|---|
| macOS host | 11+ (13+ recommended) | 15.6.1 | None | — | — |
| CPU architecture | `aarch64` | `arm64` | None | — | — |
| Rust toolchain | ≥ 1.77 (Tauri v2 MSRV) | 1.99.1 | None | Declare `rust-version` | 1 |
| Rust edition | 2021 | 2021 | None | — | — |
| Cargo | Matching rustc | 1.99.1 | None | — | — |
| Target triple | `aarch64-apple-darwin` | Installed | None | — | — |
| Xcode CLT | Required | Present | None | — | — |
| clang | Required | Present | None | — | — |
| Full Xcode | Optional | Absent | Low | Consider for signing | 6 |
| Tauri CLI | v2.x | 2.12.4 | None | — | — |
| `tauri` crate | v2 | 2.12.5 resolved | None | — | — |
| `tauri-build` | v2, as **build** dependency | **Absent from manifest** | **Blocking** | Add `[build-dependencies]` | 2 |
| `build.rs` content | Must call `tauri_build::build()` | Only prints rerun directive | **Blocking** | Rewrite `build.rs` | 2 |
| Tauri entry point | `tauri::Builder` + `generate_context!` | **Absent** | **Blocking** | Replace demo `main()` | 2 |
| Bundle icons | `.icns` + PNG set | **Absent** | **Blocking** for bundling | Create `src-tauri/icons/` | 2 |
| `bundle.icon` config | Array of icon paths | **Absent** | **Blocking** for bundling | Add to `tauri.conf.json` | 2 |
| `bundle.targets` | macOS-appropriate | Lists 4 foreign targets | **High** | Restrict to `app`,`dmg` | 2 |
| Capability `$schema` | Must resolve | Dangling (`gen/` absent) | Medium | Auto-fixed by `tauri_build::build()` | 2 |
| Disk space | ≥ 10 GiB free | **6.5 GiB** | **Blocking** | Free space | 1 |
| `libwebp-sys` | Vendored C | 0.9.6; prior `out/` exists | Low | — | — |
| `zstd-sys` | Vendored C | 2.1.2; prior `out/` exists | Low | — | — |
| `bzip2-sys` | Vendored C | 0.1.13; prior `out/` exists | Low | — | — |
| `lzma-sys` | Vendored C | 0.1.20; prior `out/` exists | Low | — | — |
| `objc2` | Single major | **0.5.3 AND 0.6.5** | Medium | Align with Tauri's 0.6.x | 3 |
| `objc2-app-kit` | Single major | **0.2.2 AND 0.3.2** | Medium | Align with Tauri's 0.3.x | 3 |
| `core-graphics` | Single major | **0.24.0 AND 0.25.0** | Medium | Align with Tauri's 0.25.x | 3 |
| `ort` | Optional, pre-release | 2.0.0-rc.15 locked | Medium | Do not enable without review | 5+ |
| `ort-sys` | Optional | Locked | Medium | May download binaries; review | 5+ |
| `ffmpeg-next` | Not present | Absent | **High** when added | Prefer bundled sidecar | 5+ |
| `libheif-rs` | Not present | Absent | High when added | `brew install libheif` | 5+ |
| `pdfium-render` | Not present | Absent | **High** when added | Prebuilt blob supply-chain review | 5+ |
| `unrar` | Not present | Absent | Medium when added | Licensing review | 5+ |
| Homebrew | `/opt/homebrew` (ARM64) | 7.0.10 at `/opt/homebrew` | None | — | — |
| ffmpeg | Not yet required | Present at `/opt/homebrew/bin` | Low | — | 5+ |
| Node / npm | Not required | v22.23.4 | None | — | — |
| Frontend build step | None needed | None | None | — | — |
| Tailwind CDN | Must be vendored for offline | Remote CDN | Medium | Vendor locally | 4 |
| CSP | Should be configured | **Absent** | Medium | Add `app.security.csp` | 4 |
| Entitlements | Needed for distribution | **Absent** | High | Author `.entitlements` | 6 |
| `Info.plist` usage strings | Needed for TCC prompts | **Absent** | High | Add via `bundle.macOS` | 3 |
| `LICENSE` | MIT per manifest | **Absent** | None (legal) | Add file | 1 |
| CI | Recommended | **Absent** | None | Add `macos-14` workflow | 2 |

### 9.1 Matrix summary

| Category | Count |
|---|---|
| **Blocking** issues (prevent any build/launch) | 5 — `tauri-build` dep, `build.rs`, entry point, icons+config (bundling), disk space |
| **High** risk | 5 — bundle targets, ffmpeg-native, pdfium-blob, entitlements, Info.plist |
| **Medium** risk | 8 — objc2/core-graphics duplication, ort, schema, CDN, CSP, unrar, ort-sys, ffmpeg later |
| **Low** risk | 5 — C sys crates, CLT, ffmpeg presence, Xcode full |
| **None** | Host, arch, rustc, cargo, Tauri CLI, Node |

---

## 10. Build Readiness Conclusion

**Verdict: READY FOR PHASE 2 AFTER FOUR SMALL CHANGES AND ONE ENVIRONMENTAL FIX.**

The Apple Silicon environment is not a source of difficulty. The host is native ARM64, the compiler is current, clang works, the Tauri CLI is already installed at a matching version, and every native C dependency vendors its source and has demonstrably compiled on this machine before.

The obstacles are:

1. **Disk space** — 6.5 GiB free against an estimated 8–14 GiB need. Environmental, trivially fixed.
2. **`tauri-build` build dependency** — one manifest line.
3. **`build.rs`** — one function call.
4. **Tauri entry point** — one function body.
5. **Icons + bundle config** — for bundling, not for dev mode.

**Items 2–4 are the entire distance between the current repository and a launching window.** That is a small and well-understood change set. It is important not to overstate the difficulty of *buildability* even while being clear about the difficulty of *functionality*.

The genuinely hard build risks lie ahead, not behind: FFmpeg native linkage, PDFium binary distribution, HEIC codec support, and ONNX Runtime. Those should be introduced one at a time, each behind a feature flag, each with a verified build before the next is added.

**No compilation was performed. No build success is claimed.**

---

*End of Artifact 6.*
