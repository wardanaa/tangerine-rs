# PHASE 0 — Artifact 7: Security and Filesystem Safety

**Project:** Tangerine-RS
**Artifact ID:** A7
**Audit mode:** Read-only
**Audit date:** 2026-10-23

---

## 1. Scope and Method

This artifact assesses three things the PRD makes strong promises about:

1. **Non-destructive file handling** (`PRD.md:206-208`) — sources never overwritten or deleted; outputs use atomic writes.
2. **Absolute offline privacy** (`PRD.md:199-201`) — no outbound network for any file processing.
3. **General filesystem and process safety** — external command execution, resource exhaustion, untrusted input.

The audit is static. No file was written, no command was executed against user data, no network test was performed.

### 1.1 The promises under audit

| Promise | PRD text | Enforcement mechanism claimed |
|---|---|---|
| Non-destructive | "File sumber tidak boleh pernah ditimpa (*overwrite*) atau dihapus." (`L207`) | Collision-avoiding naming + atomic temp write (`L208`) |
| Atomic | "menulis ke file `.tmp` terlebih dahulu, lalu melakukan *rename* setelah proses berhasil 100%" (`L208`) | tempfile + rename |
| Offline | "Aplikasi **dilarang** melakukan koneksi jaringan keluar" (`L200`) | "manifes izin aplikasi harus menonaktifkan izin akses jaringan" (`L201`) |

Each is assessed against the actual code.

---

## 2. Non-Destructive Operation Assessment

### 2.1 What the code does

The relevant function is `ConversionEngine::resolve_non_destructive_output_path` (`main.rs:464-486`):

```rust
pub fn resolve_non_destructive_output_path(source: &Path, target_ext: &str) -> PathBuf {
    let parent = source.parent().unwrap_or_else(|| Path::new("."));
    let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("converted");

    let clean_ext = target_ext.trim_start_matches('.');
    let initial_candidate = parent.join(format!("{stem}.{clean_ext}"));

    if !initial_candidate.exists() && initial_candidate != source {
        return initial_candidate;
    }

    let mut counter = 1u32;
    loop {
        let candidate = parent.join(format!("{stem} ({counter}).{clean_ext}"));
        if !candidate.exists() && candidate != source {
            return candidate;
        }
        counter += 1;
    }
}
```

### 2.2 Assessment

| Property | Verdict | Notes |
|---|---|---|
| Avoids overwriting an existing file **at resolution time** | ✅ Yes | Probes `exists()` before returning |
| Avoids producing the same path as the source | ✅ Yes | `candidate != source` guard |
| Implements the PRD's `name (1).ext` convention | ✅ Yes | `L480` |
| Handles same-extension conversion (e.g. PNG → PNG) | ✅ Yes | Falls through to counter |
| **Safe under concurrency** | ❌ **No** | TOCTOU race — see §2.3 |
| Handles symlinks | ⚠️ Partially | `exists()` follows symlinks; a dangling symlink would report `false` and then be written *through* |
| Handles read-only directories | ⚠️ Not checked | Failure surfaces later as an I/O error, which is acceptable but not graceful |
| Handles permission errors | ⚠️ Not pre-checked | Acceptable; error propagates |
| Handles very long filenames | ❌ Not handled | Counter loop can push past `NAME_MAX`; would error, not corrupt |
| Handles case-insensitive filesystems (APFS default) | ⚠️ **Not handled** | `exists()` is case-insensitive on APFS by default, so this actually *helps* — but `foto.JPG` vs `foto.jpg` comparisons elsewhere in the frontend use `.toLowerCase()` explicitly (`ui/index.html:1136`), showing the author was aware of the issue in JS but not in Rust |
| Infinite loop protection | ⚠️ None | `counter: u32` would wrap only after 4 billion iterations; practically safe but unbounded in principle |

### 2.3 The TOCTOU race (real defect)

**Sequence:**

```text
Thread A: resolve(path) → "holiday.jpg" (does not exist) ✓
Thread B: resolve(path) → "holiday.jpg" (does not exist) ✓   ← same answer
Thread A: write temp, persist("holiday.jpg") → success
Thread B: write temp, persist("holiday.jpg") → OVERWRITES A's output
```

`convert_batch_images` (`main.rs:490-497`) uses `rayon::par_iter`. **If the same source path appears twice in the batch, or two batches run concurrently on the same file, both threads resolve the same free name.**

This is not hypothetical for a "drag the same file twice" or "two rapid conversions" scenario. The user-visible effect is one output silently replacing another — the exact outcome the PRD forbids.

### 2.4 The atomic write: correct in intent, wrong primitive

`convert_single_image_atomic` (`main.rs:500-527`):

```rust
let temp_file = tempfile::Builder::new()
    .prefix(".tangerine_tmp_")
    .suffix(&format!(".{target_ext}"))
    .tempfile_in(parent_dir)
    .context("Gagal menyiapkan file sementara atomik")?;

img.save_with_format(temp_file.path(), fmt)?;

temp_file.persist(&final_output)
    .map_err(|e| e.error)
    .context("Gagal menyimpan file hasil konversi secara atomik")?;
```

**What is right:**

| Aspect | Verdict |
|---|---|
| Temp file created in the **same directory** as the final output | ✅ Correct — guarantees same filesystem, so `rename` is atomic |
| Temp file has a distinct prefix (`.tangerine_tmp_`) | ✅ Correct — visible and identifiable |
| Temp file cleaned up on drop if persist is not reached | ✅ Correct — `tempfile` guarantees this |
| Encoding happens before persist | ✅ Correct — the final name only appears when content is complete |
| Preserves the target extension on the temp file | ✅ Reasonable (some encoders care) |

**What is wrong:**

`tempfile`'s `NamedTempFile::persist()` **overwrites** an existing destination. Verified in the vendored crate source:

```rust
// tempfile-3.27.0/src/file/mod.rs:204
pub fn persist<P: AsRef<Path>>(mut self, new_path: P) -> Result<(), PathPersistError> {
    match imp::persist(&self.path, new_path.as_ref(), true) {   // ← true = overwrite
```

The companion method is documented explicitly:

```rust
// tempfile-3.27.0/src/file/mod.rs:221-224
/// Persist the temporary file at the target path if and only if no file exists there.
/// If a file exists at the target path, fail.
pub fn persist_noclobber<P: AsRef<Path>>(...)
```

**So the code has the right structure but the wrong final call.** `persist_noclobber` is the primitive that matches the PRD's guarantee, and it is a one-word change.

**Severity:** Medium. The collision check usually prevents the overwrite, so the bug only manifests under the race in §2.3. But it is precisely the guarantee the PRD makes most emphatically, and the fix is trivial.

### 2.5 The second writer that is not atomic at all

`compress_image_to_exact_size` (`main.rs:531-563`) ends with:

```rust
let output_path = Self::resolve_non_destructive_output_path(source, "webp");
fs::write(&output_path, payload).context("Gagal menulis file hasil kompresi ukuran pasti")?;
```

**This bypasses the atomic pattern entirely.** `fs::write` truncates and writes in place. If the process is killed mid-write, a **truncated or corrupt `.webp` is left at the final path** — exactly the failure the PRD's atomic-write requirement exists to prevent.

**Severity:** Medium-High. It is the *only* implemented "File Tool" and therefore the most likely code path to be exercised, and it violates the stated guarantee directly. It also has the same TOCTOU race.

### 2.6 Summary of non-destructive findings

| ID | Finding | Severity | Evidence | Fix |
|---|---|---|---|---|
| FS-01 | `persist()` overwrites; should be `persist_noclobber()` | Medium | `main.rs:521-524`; `tempfile-3.27.0/src/file/mod.rs:204,256` | One-word change |
| FS-02 | TOCTOU race in output-name resolution under `rayon` | Medium | `main.rs:464-497` | Atomic claim (`OpenOptions::create_new`) |
| FS-03 | `compress_image_to_exact_size` uses non-atomic `fs::write` | **Medium-High** | `main.rs:561` | Reuse the temp+persist pattern |
| FS-04 | Dangling symlink could be written through | Low | `main.rs:474,481` (`exists()` follows links) | Use `symlink_metadata` |
| FS-05 | No filename-length guard on the counter loop | Low | `main.rs:478-485` | Bound the counter, handle `NAME_MAX` |
| FS-06 | No pre-flight writability check | Low | — | Optional; errors propagate acceptably |

**Positive finding:** the *architecture* of non-destructive naming is sound and the temp-file-in-same-directory choice is correct and shows real understanding. The defects are in primitive selection, not in design.

---

## 3. Output Collision Handling

### 3.1 Behaviour matrix

| Scenario | Current behaviour | PRD-compliant? |
|---|---|---|
| Target name free | Writes to `stem.ext` | ✅ |
| Target name taken | Writes to `stem (1).ext` | ✅ |
| `stem (1)` also taken | `stem (2).ext`, … | ✅ |
| Source converted to its own extension (`a.png` → `a.png`) | Falls to counter → `a (1).png` | ✅ Correct and non-destructive |
| Two threads resolve simultaneously | **One overwrites the other** | ❌ FS-02 |
| Compression path | **Overwrites / truncates** | ❌ FS-03 |
| Case-variant exists (`a.JPG` vs `a.jpg` on APFS) | `exists()` is case-insensitive → counter used | ✅ Accidentally correct on APFS; **would differ on case-sensitive APFS** |
| Target directory not writable | I/O error propagates | ⚠️ Acceptable but not graceful |
| Source is a symlink | `file_stem` resolves the link name; output placed beside the link | ⚠️ Ambiguous semantics, undocumented |

### 3.2 Naming-convention inconsistency (OBSERVED)

The PRD specifies `foto (1).jpg` **or** `foto_converted.jpg` "sesuai preferensi pengguna" (per user preference) — `PRD.md:207`.

- **Rust** implements only the counter style (`main.rs:480`).
- **Frontend** offers both styles in a Settings dropdown (`ui/index.html:317-320`) and implements both (`ui/index.html:1133`).
- **No persistence exists** — the frontend setting lives in a JS variable (`state.namingStyle`) and is lost on reload.
- **No channel exists** to convey the preference to Rust.

**Consequence:** the settings UI is decorative. The backend always uses counter style.

### 3.3 Cancellation safety

The PRD requires that a cancelled conversion leaves no corrupt file (`PRD.md:208`).

| Requirement | Current state |
|---|---|
| Cancellation mechanism | **None exists** — no token, no abort handle, no channel |
| Temp cleanup on cancel | `tempfile` would clean up on drop — but nothing ever drops it early, because cancellation is impossible |
| Partial-output safety | The conversion path is safe (temp then persist); the compression path is **not** (`fs::write`) |

**Assessment:** cancellation safety is **unimplemented and untestable**. The PRD's guarantee cannot be met until a cancellation mechanism exists. This is a genuine gap, not a defect in existing code.

---

## 4. Atomic Write Design

### 4.1 Current design vs. recommended design

**Current (conversion path):**
```text
resolve name (racy)
  → tempfile_in(parent)
  → encode into temp
  → persist(final)          ← overwrites
```

**Recommended:**
```text
loop:
  candidate = next_free_name(source, ext)
  match OpenOptions::new().write(true).create_new(true).open(candidate):
    Ok(handle) → atomic claim acquired, break
    Err(AlreadyExists) → try next candidate
  Err(other) → fail

write into a temp file in the same directory
fsync the temp file
rename(temp, candidate)     ← atomically replaces our own claimed placeholder
fsync the parent directory
```

**Why this is better, concretely:**

| Property | Current | Recommended |
|---|---|---|
| No overwrite of a *foreign* file | Usually (racy) | **Always** — `create_new` fails if the name exists |
| No overwrite of our *own* concurrent output | ❌ | ✅ |
| No truncated file on crash | ✅ for conversion, ❌ for compression | ✅ |
| Durable across power loss | ❌ (no `fsync`) | ✅ (with `fsync`) |
| Requires no lock files | ✅ | ✅ |

### 4.2 The `fsync` omission (OBSERVED)

Neither the conversion path nor the compression path calls `sync_all()` / `fsync()`.

`rename` is atomic with respect to *concurrent readers*, but it is **not durable** across a power failure unless the file contents have been flushed. The PRD says "tidak meninggalkan file rusak (*corrupt*) jika pengguna membatalkan proses" (no corrupt file if the user cancels) — cancellation, not power loss. So the PRD's literal requirement is met for the conversion path.

**However**, for a file converter handling irreplaceable user data, `fsync` before rename is the correct standard. Its absence is a real (if lower-priority) durability gap: after a crash, a zero-length or partially-flushed output file can appear at the final name.

**Severity:** Low-Medium. **Recommendation:** add `sync_all()` before persist, and `fsync` the parent directory after rename.

### 4.3 Same-filesystem assumption

`tempfile_in(parent_dir)` is correct: it guarantees the temp file is on the same filesystem as the destination, which is what makes `rename` atomic. If it had used the system temp directory, `rename` would fail with `EXDEV` across volumes.

**This is a genuinely good decision** and should be preserved.

Edge case: if `parent_dir` is a network volume or a FUSE mount, `rename` atomicity is not guaranteed by the OS. Not handled, not documented. Low risk for the stated use case.

---

## 5. External Command Safety

### 5.1 All external process invocations

There are exactly six `Command::new` sites, all in `spawn_platform_terminal` (`main.rs:618-650`):

| Line | Command | Arguments | Platform |
|---|---|---|---|
| 621 | `open` | `["-a", "Terminal"]` + `dir` | macOS |
| 629 | `wt.exe` | `["-d"]` + `dir` | Windows |
| 634 | `powershell.exe` | `["-NoExit", "-Command", format!("Set-Location '{}'", dir.display())]` | Windows |
| 642 | `x-terminal-emulator` | (none) + `current_dir(dir)` | Linux |
| 645 | `gnome-terminal` | `["--working-directory"]` + `dir` | Linux |
| 646 | `konsole` | `["--workdir"]` + `dir` | Linux |

### 5.2 Assessment

| Risk | macOS | Windows | Linux |
|---|---|---|---|
| **Shell interpolation** | ✅ None — uses `Command` args, not `sh -c` | ❌ **YES** — see below | ✅ None |
| Unescaped paths | ✅ Passed as a single argv element | ❌ **Single-quote wrapping is not escaping** | ✅ Passed as argv |
| Argument injection | ✅ Low — `dir` is a separate arg | ⚠️ Paths containing `'` break out | ✅ Low |
| Environment inheritance | Inherits full environment | Inherits | Inherits |
| Unbounded execution | ❌ Not bounded (but these are GUI launchers) | ❌ | ❌ |
| Exit-code validation | ❌ **Not checked** | ❌ | ❌ |
| Executable path resolution | Relies on `PATH` | `wt.exe` via `PATH`; `powershell.exe` via `PATH` | `PATH` |
| Cancellation of subprocess | ❌ None | ❌ | ❌ |

### 5.3 The Windows command-injection issue (OBSERVED)

```rust
// main.rs:634-637
Command::new("powershell.exe")
    .args(["-NoExit", "-Command", &format!("Set-Location '{}'", dir.display())])
```

Wrapping a path in single quotes does **not** escape a path containing a single quote. A directory named `C:\Users\x\it's here` produces:

```powershell
Set-Location 'C:\Users\x\it's here'
```

which is a PowerShell parse error at best, and with crafted input could execute additional statements. PowerShell also treats certain characters specially even inside single quotes in some contexts.

**Severity:** Medium (Windows-only, and the path comes from a user's own drag, so the threat model is self-inflicted rather than remote). **But it is a real injection pattern and should be fixed** — use `-LiteralPath` with proper escaping, or pass the directory via `current_dir()` instead of a command string.

**Note:** this is dead code on macOS, so it does not affect the current target. It should be fixed before any Windows work begins.

### 5.4 macOS path assessment

```rust
Command::new("open").args(["-a", "Terminal"]).arg(dir).spawn()
```

| Aspect | Verdict |
|---|---|
| No shell involved | ✅ Safe from injection |
| Path passed as a discrete argv element | ✅ Correct |
| `open` resolves `-a Terminal` via LaunchServices | ✅ Reasonable |
| Hardcoded to Terminal.app | ⚠️ PRD requires iTerm2 support (`PRD.md:127`) |
| Exit code ignored | ⚠️ A failure to launch is invisible to the user |
| Spawned process not tracked | ⚠️ No way to detect early failure |

**This is the safest of the six and is acceptable as-is**, with the caveat that failures are silent.

### 5.5 Missing subprocess safety infrastructure

| Control | Present? | Needed for |
|---|---|---|
| Timeout | ❌ | Future FFmpeg invocations |
| Cancellation | ❌ | PRD §6 cancellation |
| Exit-code validation | ❌ | Detecting conversion failure |
| stderr capture | ❌ | Diagnostics |
| Working-directory pinning | ⚠️ Linux only | Consistency |
| Argument array (no shell) | ✅ macOS/Linux; ❌ Windows PowerShell | Security |

**This is the most important forward-looking gap.** When FFmpeg is introduced (Phase 5+), every one of these controls becomes mandatory. An unbounded `ffmpeg` subprocess on a malformed file can hang indefinitely or consume unbounded disk. The PRD's resource-safety and cancellation requirements depend on infrastructure that does not exist.

**Recommendation:** before adding any media processing, build a small subprocess wrapper that enforces: argument-array invocation, timeout, cancellation token, exit-code check, captured stderr, and temp-file management. It should be the *first* thing built in Phase 5.

---

## 6. Offline Requirement Analysis

### 6.1 The claim

`PRD.md:199-201`:

> "Aplikasi **dilarang** melakukan koneksi jaringan keluar untuk pemrosesan file apa pun. Seluruh konversi, pengenalan teks/wajah untuk redaksi, dan pembacaan metadata berjalan 100% di perangkat pengguna."
>
> "Pada macOS dan Linux (Flatpak/Snap), manifes izin aplikasi harus menonaktifkan izin akses jaringan (`network` sandbox entitlement dicabut pada *worker process*)."

`README.md:17` reinforces this by describing `capabilities/default.json` as providing "0% izin jaringan keluar".

### 6.2 Layer-by-layer enforcement analysis

| Layer | What would enforce offline | Current state | Verdict |
|---|---|---|---|
| **Application code** | No HTTP client in Rust | ✅ No `reqwest`/`hyper`/`curl` calls in `main.rs` | ✅ Currently true |
| **Dependency tree** | No network-capable crates | ❌ `tauri` depends on `reqwest` (visible in `Cargo.lock` `tauri` dependency list) | ❌ HTTP stack is linked in |
| **Frontend assets** | All assets local | ❌ **Tailwind + Google Fonts loaded from CDNs** (`ui/index.html:7-10`) | ❌ **Network required** |
| **CSP** | `connect-src 'none'`, `default-src 'self'` | ❌ No CSP configured | ❌ Unrestricted |
| **Capability file** | Restricts webview IPC | ✅ Present, but governs IPC only | ⚠️ Not a network control |
| **App Sandbox entitlement** | Omit `com.apple.security.network.client` | ❌ No entitlements file exists | ❌ Not enforced |
| **Hardened Runtime** | Not a network control | ❌ Not configured | — |
| **Firewall / OS-level** | N/A | — | — |

### 6.3 The critical distinction the PRD conflates

The PRD says the *permission manifest* will disable network access. This conflates two different mechanisms:

1. **Tauri capability permissions** (`capabilities/*.json`) — control which **IPC commands** the webview may call. They do **not** control network access. There is no "network permission" in Tauri's capability system to revoke.
2. **macOS App Sandbox entitlements** (`*.entitlements`) — control what the **process** may do, including whether it may open outbound sockets (`com.apple.security.network.client`). **This is the real mechanism**, and it does not exist in the repository.

**So the PRD's stated enforcement mechanism is the wrong mechanism.** The capability file cannot deliver the guarantee; only an entitlement can, and only for a sandboxed build.

### 6.4 Findings

| ID | Finding | Severity | Evidence |
|---|---|---|---|
| OFF-01 | Frontend requires network for styling and fonts | **High** — contradicts the core privacy claim | `ui/index.html:7-10` |
| OFF-02 | No CSP; webview may load and execute remote resources | High | `tauri.conf.json` has no `security.csp` |
| OFF-03 | No App Sandbox entitlement to deny network client | High | No `.entitlements` file |
| OFF-04 | `tauri` pulls `reqwest`; an HTTP stack is linked | Medium | `Cargo.lock` `tauri` deps |
| OFF-05 | README misdescribes what the capability file does | Medium | `README.md:17` |
| OFF-06 | `withGlobalTauri: true` widens the webview attack surface | Medium | `tauri.conf.json:11` |
| OFF-07 | No runtime network monitor or assertion | Low (defence in depth) | — |

### 6.5 What genuine offline enforcement would require

| Requirement | Implementation | Phase |
|---|---|---|
| No remote assets | Vendor Tailwind (build-time or a local CSS file) and self-host fonts, or drop both | 4 |
| Restrictive CSP | `default-src 'self'; connect-src 'none'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'` | 4 |
| Sandbox without network | `.entitlements` with `com.apple.security.app-sandbox` and **without** `com.apple.security.network.client` | 6 |
| Dependency audit | Remove network-capable crates not required; accept that `tauri`/`reqwest` remain but are unused by application code | 2 |
| Runtime assertion | Optional: a debug-only check that no outbound socket is opened | 6 |
| Verification | `nettop` / Little Snitch observation during a conversion, in a sandboxed build | 6 |

**Note on `reqwest`:** because Tauri depends on it, an HTTP client is compiled into the binary whether or not application code uses it. This is not itself a privacy violation — unused code does not make requests — but it means the offline guarantee cannot be established by *absence of capability*. It must be established by *absence of invocation*, verified by observation, plus sandbox enforcement.

### 6.6 Verdict on the offline claim

> **The offline claim is DOCUMENTED but NOT ENFORCED, and is currently CONTRADICTED by the frontend.**

A user who opens this application without network access gets an unstyled page. A user with network access has their webview fetch from two third-party CDNs on every launch — which is precisely the kind of telemetry-adjacent behaviour the PRD promises to eliminate.

This must be fixed before any privacy claim can be made in user-facing material. It is a **Phase 4 blocker** for the privacy story, though not for functionality.

---

## 7. Unsafe Filesystem Operations

### 7.1 Inventory of filesystem operations

| Operation | Location | Risk assessment |
|---|---|---|
| `image::open(source)` | `main.rs:501, 532` | ⚠️ Reads arbitrary user-supplied path; **decoder robustness matters** (see §8) |
| `path.is_dir()` | `main.rs:147, 600` | ✅ Read-only |
| `candidate.exists()` | `main.rs:474, 481` | ⚠️ Follows symlinks; TOCTOU |
| `tempfile_in(parent_dir)` | `main.rs:511` | ✅ Correct |
| `save_with_format(temp_path, fmt)` | `main.rs:517` | ✅ Writes to temp only |
| `temp_file.persist(final)` | `main.rs:522` | ❌ **Overwrites** (FS-01) |
| `fs::write(output_path, payload)` | `main.rs:561` | ❌ **Non-atomic, truncating** (FS-03) |
| `PathBuf::from(user_string)` | `main.rs:721` | ⚠️ **No validation of incoming paths** |
| `Command::new(...).arg(dir)` | `main.rs:618-650` | ⚠️ See §5 |

### 7.2 The unvalidated-path issue (OBSERVED)

```rust
// main.rs:721
let source_paths: Vec<PathBuf> = req.files.iter().map(PathBuf::from).collect();
```

`handle_execute_slice_action` accepts arbitrary strings from the frontend and converts them to paths with **no validation whatsoever**. There is:

- No canonicalisation
- No check that the path came from a drag (i.e. no provenance check)
- No confinement to a user-approved directory
- No symlink resolution
- No existence check before use

**Threat assessment:** in the intended architecture, paths arrive from a native drag, which conveys the user's intent and (in a sandbox) an access grant. But the IPC boundary does not verify this. Any code able to call `execute_slice_action` — including a compromised webview, or a future plugin — can request conversion of any readable file and write outputs beside it.

**This matters more than it might appear** because:
1. The frontend currently runs remote JavaScript from `cdn.tailwindcss.com` (OFF-01). A compromised CDN script executes with full IPC access.
2. There is no CSP (OFF-02) to constrain what scripts may run.
3. The `execute_slice_action` handler has a catch-all success path, so malformed input is not even reported.

**Chain:** remote script → IPC → arbitrary path conversion. This is a genuine, if indirect, security concern created by the combination of OFF-01, OFF-02, and the unvalidated path handling.

**Severity:** Medium today (nothing is functional), **High** once the app is functional and shipped.

**Recommendations:**
1. Vendor the frontend assets (removes the remote-script vector).
2. Add a CSP.
3. Have the backend treat the *drop event* as the provenance authority, and validate paths against the most recent drop session.
4. Reject paths outside the drag session's approved set.

### 7.3 Directory traversal

No path is constructed from user input in a way that permits `../` traversal *into* a different directory, because output paths are always `source.parent().join(name)`. The stem is derived from the source filename via `file_stem()`, which cannot contain `/`.

**However:** a filename consisting of only dots (e.g. `...`) or a stem of `..` could produce surprising results. `file_stem("...")` yields `"..."`; joined as `"...jpg"` this is harmless. Low risk.

### 7.4 Unicode and path handling

| Aspect | Status |
|---|---|
| Non-UTF-8 paths | ⚠️ `to_str()` returns `None` → falls back to `"converted"` (`main.rs:469`). **Silent data loss of the original name.** |
| Paths with spaces | ✅ Handled (no shell interpolation on macOS) |
| Unicode normalisation (NFD on APFS) | ⚠️ Not considered; could cause duplicate-looking filenames |
| Very long paths | ⚠️ Not handled |
| Emoji / combining characters | ⚠️ Not handled |

The `to_str()` fallback at `main.rs:469` is worth noting: a file whose name is not valid UTF-8 (legal on macOS, which allows arbitrary bytes except `/` and NUL) would be converted to an output named `converted.jpg` — losing the association with its source. Rare, but a real correctness gap for a file utility.

---

## 8. Resource Safety

### 8.1 Threat inventory

| Risk | Mechanism | Current exposure | Severity |
|---|---|---|---|
| **Decompression bomb** | Crafted archive expands enormously | Archive handling not implemented | Latent (High when implemented) |
| **Malformed media → decoder crash** | Buffer overrun in C decoders | `image` uses Rust decoders mostly, but `ravif` (AVIF) and `libwebp-sys` are C | Medium |
| **Memory exhaustion from huge images** | `image::open` decodes fully into memory | **Real.** A 100k×100k PNG would allocate ~40 GB | **High** |
| **Unbounded parallelism** | `rayon::par_iter` over N files | Each worker decodes a full image; N = core count (8) | Medium |
| **Infinite processing loop** | Malformed input causing a codec hang | No timeout anywhere | Medium |
| **Unbounded temp files** | Temp files accumulate on repeated failure | `tempfile` cleans on drop; a crash leaves them | Low |
| **Invalid metadata** | EXIF with absurd dimensions | Not parsed | Latent |
| **Untrusted paths** | See §7.2 | **High** | High |
| **Disk exhaustion from output** | Writing a large output | No free-space check | Medium |

### 8.2 The image memory issue, concretely

```rust
let img = image::open(source)?;          // decodes the ENTIRE image into memory
let rgba = img.to_rgba8();               // ANOTHER full copy, 4 bytes/pixel
```

For `compress_image_to_exact_size`, both `img` and `rgba` exist simultaneously. A 50-megapixel image (e.g. from a modern camera or a panorama) is:

- `img` (RGB8): ~150 MB
- `rgba`: ~200 MB
- Total: **~350 MB for one image**

With 8 rayon workers on `convert_batch_images`, a batch of large images could reach **~2.8 GB** just for decoded pixel buffers. On a 16 GiB machine this is survivable but not comfortable; on an 8 GiB machine it would swap heavily or be OOM-killed.

**Additionally:** there is **no dimension limit and no pixel-count check**. `image` has `Limits` support (`image::io::Limits`) which is not used. A maliciously crafted image declaring enormous dimensions could attempt a multi-gigabyte allocation.

**Recommendations:**

| Control | Implementation |
|---|---|
| Dimension limit | Check `image::ImageReader::with_guessed_format()?.into_dimensions()` before full decode |
| Pixel budget | Reject or downscale images above N megapixels |
| Bounded concurrency | Limit rayon to a memory-aware pool size, not core count |
| Streaming where possible | For format conversion, stream rather than full-decode where the format allows |
| Free-space check | Verify available space before writing large outputs |

### 8.3 Archive bombs (latent)

Not currently exploitable because archive extraction is unimplemented. **When implemented**, the standard controls must be present:

- Maximum total uncompressed size
- Maximum compression ratio
- Maximum file count
- Maximum path depth
- Rejection of absolute paths and `../` entries (Zip Slip)

The `zip`, `tar`, `flate2`, and `sevenz-rust` crates are already declared (unused). None of these controls exist. **This is a Phase 5 requirement, not a Phase 0 finding.**

### 8.4 Concurrency safety

| Aspect | Assessment |
|---|---|
| Data races | ✅ Rust prevents memory races; no `unsafe` in the codebase |
| Mutex poisoning | ⚠️ `.lock().unwrap()` panics on poison (`main.rs:428, 591, 694`) |
| Deadlock risk | ✅ Low — no nested locks observed |
| `rayon` panic propagation | ⚠️ A panic in one worker (e.g. from `webp::Encoder::encode`'s internal `.unwrap()`) aborts the whole batch |
| Shared state across threads | ✅ `Arc<Mutex<...>>` used correctly |

---

## 9. Dependency Provenance and Licensing

### 9.1 Project license

`Cargo.toml:6` declares `license = "MIT"`. **No `LICENSE` file exists in the repository.**

**Consequence:** the declared license cannot be verified by a consumer, and the repository does not actually grant MIT terms to anyone. This is a genuine distribution defect for an open-source project.

### 9.2 Dependency license profile (spot assessment)

A full license audit was **not performed** — that requires tooling (`cargo-deny`, `cargo-about`) which would need to be installed. The following is an assessment of the notable dependencies based on their well-known licensing:

| Crate | Typical license | Compatibility with MIT distribution |
|---|---|---|
| `tauri`, `tauri-build` | MIT / Apache-2.0 | ✅ Compatible |
| `serde`, `serde_json` | MIT / Apache-2.0 | ✅ |
| `tokio` | MIT | ✅ |
| `rayon`, `crossbeam-channel` | MIT / Apache-2.0 | ✅ |
| `image` | MIT / Apache-2.0 | ✅ |
| `webp` / `libwebp-sys` | MIT / Apache-2.0 (libwebp is BSD-3-Clause) | ✅ Compatible, **requires attribution** |
| `tempfile` | MIT / Apache-2.0 | ✅ |
| `anyhow`, `thiserror` | MIT / Apache-2.0 | ✅ |
| `arboard` | MIT / Apache-2.0 | ✅ |
| `lopdf` | MIT | ✅ |
| `printpdf` | MIT | ✅ |
| `calamine` | MIT | ✅ |
| `rust_xlsxwriter` | MIT / Apache-2.0 | ✅ |
| `zip`, `tar`, `flate2` | MIT / Apache-2.0 | ✅ |
| `sevenz-rust` | MIT / Apache-2.0 | ✅ |
| `lofty` | MIT / Apache-2.0 | ✅ |
| `symphonia` | MPL-2.0 | ⚠️ **MPL-2.0 is file-level copyleft** — compatible with MIT distribution but requires disclosing modifications to MPL-licensed files |
| `hound` | Apache-2.0 | ✅ |
| `rqrr` | MIT | ✅ |
| `objc2`, `core-graphics` | MIT / Apache-2.0 | ✅ |
| `ort` (ONNX Runtime) | MIT (ORT itself) | ✅ but ONNX models have separate licenses |

**Unverified licensing risks flagged for later:**

| Item | Concern |
|---|---|
| `unrar` (not a dependency) | UnRAR's license is **explicitly restrictive** — it forbids using the source to create a RAR *compressor*, and has redistribution conditions. This is a known licensing hazard and **must be reviewed before adoption**. |
| `pdfium-render` (not a dependency) | PDFium is BSD-3-Clause, but prebuilt binaries may bundle additional components. Provenance of the binary blob must be verified. |
| `ffmpeg` (not a dependency) | **Licensing is the biggest concern in the entire planned stack.** FFmpeg under LGPL requires dynamic linking and relinkability; under GPL it would force the entire application to GPL. Many prebuilt macOS FFmpeg binaries are GPL builds (because they include x264/x265). **Distributing a GPL-FFmpeg sidecar with an MIT application is a licensing conflict.** |
| ONNX models (UltraFace, PP-OCRv4) | Model weights have their own licenses, often research-only or non-commercial. Must be verified before bundling. |
| `libheif` | LGPL-3.0. Dynamic linking required; static linking would impose LGPL obligations on the application. |
| Tangerine branding/assets | Not copied — no assets exist in the repo (verified). ✅ Clean. |

### 9.3 Clean-room and IP assessment

| Question | Finding |
|---|---|
| Is any Tangerine for Mac source code present? | **No.** No decompiled or extracted source exists. |
| Are any Tangerine graphical assets present? | **No.** `ui/` contains only `index.html` with inline SVG icons drawn from scratch. |
| Is Tangerine branding used? | **No.** The product is named "Tangerine-RS", uses an orange citrus motif, but copies no logo or trademarked asset. |
| Is the PRD derived from reverse engineering? | **No.** `PRD.md:17` states it is based on the public website, the Mac App Store listing, and a Digital Trends article — all public sources. |
| Is behavioural inspiration lawful? | **Generally yes.** Interaction paradigms and feature sets are not copyrightable; specific code, assets, and trade dress are. |
| Trademark risk | ⚠️ **Moderate.** "Tangerine" is a registered name for an existing Mac app. Naming a product "Tangerine-RS" invites confusion. **Recommend a distinct product name before any public release.** |

**Assessment:** the repository is clean from a clean-room perspective. The IP risks are forward-looking (FFmpeg licensing, PDFium blobs, ONNX model licenses, product naming), not present-tense.

### 9.4 Supply-chain concerns

| Concern | Status |
|---|---|
| `ort-sys` may download prebuilt binaries at build time | ⚠️ Present in lock (optional, unused). **Must be reviewed before enabling `local-ai-redact`.** |
| No `cargo-deny` / `cargo-audit` configuration | ❌ Absent — no advisory checking |
| No lockfile verification in CI | ❌ No CI |
| 704 transitive packages for 8 used crates | ⚠️ Large attack surface |
| No vendoring | ⚠️ Builds depend on network access to crates.io |

---

## 10. Findings Summary

### 10.1 Prioritized security and safety findings

| ID | Finding | Severity | Confidence | Evidence | Recommendation | Phase |
|---|---|---|---|---|---|---|
| OFF-01 | Frontend loads Tailwind and fonts from remote CDNs, contradicting the offline guarantee | **High** | OBSERVED | `ui/index.html:7-10` | Vendor all assets locally | 4 |
| OFF-02 | No CSP configured; remote scripts execute with full IPC access | **High** | OBSERVED | `tauri.conf.json` (no `security.csp`) | Add restrictive CSP | 4 |
| OFF-03 | No App Sandbox entitlement; no network-denial mechanism | **High** | OBSERVED | No `.entitlements` file | Author entitlements | 6 |
| SEC-01 | Unvalidated paths accepted from the webview into conversion commands | **High** (once functional) | OBSERVED | `main.rs:721` | Validate against drop session | 4 |
| FS-03 | Compression writes non-atomically with `fs::write`; can leave corrupt output | Medium-High | OBSERVED | `main.rs:561` | Use temp + persist | 5 |
| FS-01 | `persist()` overwrites instead of `persist_noclobber()` | Medium | OBSERVED | `main.rs:521-524` | One-word change | 5 |
| FS-02 | TOCTOU race in output naming under parallel conversion | Medium | OBSERVED | `main.rs:464-497` | Atomic claim via `create_new` | 5 |
| RES-01 | No image dimension or pixel-count limits; large images can exhaust memory | **High** | OBSERVED | `main.rs:501, 532` | Add `image` limits | 5 |
| RES-02 | `rayon` parallelism scales with cores without memory awareness | Medium | OBSERVED | `main.rs:490-497` | Bound pool by memory budget | 5 |
| CMD-01 | PowerShell command string with unescaped path (injection pattern) | Medium | OBSERVED | `main.rs:634-637` | Use `current_dir()` or `-LiteralPath` | Windows work |
| CMD-02 | No timeout, cancellation, exit-code check, or stderr capture for subprocesses | Medium (High when FFmpeg lands) | OBSERVED | `main.rs:618-650` | Build a subprocess wrapper | 5 |
| OFF-04 | `tauri` pulls `reqwest`; HTTP stack linked | Medium | OBSERVED | `Cargo.lock` | Accept; document | 2 |
| OFF-05 | README misdescribes the capability file's effect on network access | Medium | OBSERVED | `README.md:17` | Correct the README | 1 |
| LIC-01 | No `LICENSE` file despite MIT declaration | Medium (legal) | OBSERVED | `Cargo.toml:6` | Add MIT text | 1 |
| LIC-02 | FFmpeg licensing unresolved (GPL vs LGPL) for planned video pipeline | **High** (future) | INFERRED | `PRD.md:168` | Resolve before Phase 5+ | 5+ |
| LIC-03 | `unrar` licensing restrictions if adopted | Medium (future) | INFERRED | `PRD.md:171` | Review before adoption | 5+ |
| LIC-04 | Product name "Tangerine-RS" risks trademark confusion | Medium (future) | INFERRED | `README.md:1` | Choose a distinct name | Pre-release |
| FS-04 | `exists()` follows symlinks; dangling links could be written through | Low | OBSERVED | `main.rs:474,481` | Use `symlink_metadata` | 5 |
| FS-05 | No `fsync`; outputs not durable across power loss | Low-Medium | OBSERVED | `main.rs:517-524` | Add `sync_all()` | 5 |
| FS-06 | Non-UTF-8 filenames silently renamed to `converted.ext` | Low | OBSERVED | `main.rs:469` | Preserve via `OsStr` | 5 |
| DEP-01 | 704 packages, 25 unused direct dependencies | Medium (audit surface) | OBSERVED | `Cargo.toml` | Trim | 2 |
| DEP-02 | No advisory/license scanning configuration | Medium | OBSERVED | No `deny.toml` | Add `cargo-deny` | 2 |
| DEP-03 | `ort-sys` may fetch prebuilt binaries at build time | Medium | OBSERVED | `Cargo.lock:3731` | Review before enabling | 5+ |

### 10.2 What is genuinely good

It would be inaccurate to present this section as purely negative. The following are real strengths:

1. **Temp file created in the destination directory.** This is the correct choice and shows understanding of atomic-rename semantics. Many implementations get this wrong by using the system temp dir.
2. **No `unsafe` code anywhere.** The entire codebase is safe Rust.
3. **No shell interpolation on macOS or Linux.** `Command` args are passed as arrays.
4. **Descriptive error contexts.** `anyhow` usage with `.context()` produces genuinely useful error messages.
5. **Dedicated collision-avoidance function.** The non-destructive naming logic is a separate, testable function — good design.
6. **No copied assets or branding.** The repository is clean-room.
7. **Rust's memory safety** eliminates entire classes of vulnerability (buffer overflows, use-after-free) in the Rust portions of the code.

### 10.3 Recommended safeguards, ordered

**Before the application ships (Phase 4):**

1. Vendor Tailwind and fonts; remove all CDN references.
2. Add a restrictive CSP (`connect-src 'none'`).
3. Validate IPC-supplied paths against the active drop session.

**Before conversion features expand (Phase 5):**

4. Switch `persist` → `persist_noclobber`.
5. Make the compression path atomic.
6. Add atomic name claiming (`create_new`) to close the TOCTOU race.
7. Add image dimension and pixel-count limits.
8. Add `fsync` before persist and after rename.
9. Build the subprocess wrapper (timeout, cancellation, exit code, stderr).

**Before any media pipeline (Phase 5+):**

10. Resolve FFmpeg licensing explicitly (LGPL build, dynamically linked, or a permissively-licensed alternative).
11. Add archive-bomb protections before implementing extraction.
12. Review `unrar`, `libheif`, and ONNX model licenses.

**Before distribution (Phase 6):**

13. Author entitlements (sandbox, no network client, appropriate file access).
14. Verify offline behaviour empirically (`nettop`, sandboxed build).
15. Add `LICENSE` and third-party attribution.
16. Resolve the product name.

---

## 11. Conclusion

**The security posture of the repository is that of an unfinished prototype: sound instincts, incomplete execution, and one claim (offline operation) that is currently false.**

The filesystem-safety design is genuinely good in structure — temp-in-same-directory, collision-avoiding names, separated resolution function. Its defects are narrow and cheap to fix: one wrong method call, one non-atomic write, one race condition.

The offline claim is the most serious present-tense problem. The PRD makes it emphatically, the README reinforces it, and the frontend violates it on every launch by fetching from two third-party CDNs with no CSP to constrain them. This is not a subtle gap; it is a direct contradiction between documented promise and observable behaviour.

The forward-looking risks are concentrated in the media pipeline. FFmpeg licensing, archive-bomb handling, and subprocess lifecycle management are all unresolved, and all become critical the moment video, audio, or archive support is attempted.

**No security control was modified. No permission was requested. No network test was performed. No file was written outside the `artifacts/` directory.**

---

*End of Artifact 7.*
