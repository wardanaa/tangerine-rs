# PHASE 0 — Artifact 4: macOS Feasibility Assessment

**Project:** Tangerine-RS
**Artifact ID:** A4
**Audit mode:** Read-only
**Audit date:** 2026-10-23
**Host:** MacBook Air class, Apple Silicon ARM64, macOS 15.6.1 (24G90)

---

## 0. Purpose, Scope and Epistemic Rules

This artifact assesses the single capability on which the entire product premise rests:

> **Detect a file being dragged from Finder, determine what that file is, present an actionable radial HUD at the cursor, and receive the drop — all before the user releases the mouse button.**

This is a **feasibility assessment**, not an implementation. No native code was written, compiled, or run. No permission was requested from macOS. No security setting was inspected or altered.

### Epistemic rules applied

The distinction below is maintained strictly throughout:

| Label | Meaning |
|---|---|
| **PROVEN (documented API)** | Behaviour specified in Apple's published API surface and documented semantics. Not tested here. |
| **PLAUSIBLE** | Consistent with documented API behaviour and widely-reported practice, but with material caveats that could invalidate it in this specific combination. |
| **HYPOTHESIS** | Technically coherent but unverified; the PRD asserts it and the repository's comments repeat it. |
| **UNVERIFIED** | Requires an executable experiment. **This is the default status for anything load-bearing.** |
| **KNOWN-BAD** | A documented limitation that will definitively prevent a naive approach from working. |

**The PRD's central technical claim is a HYPOTHESIS, not a fact.** `PRD.md:139` states:

> "Di macOS, `NSPasteboard` menyimpan daftar URL file (`public.file-url`) sejak awal *drag* dimulai di Finder, sehingga aplikasi dapat langsung mengetahui ekstensi file bahkan sebelum jendela Radial HUD muncul."

("On macOS, `NSPasteboard` stores the list of file URLs (`public.file-url`) from the start of the drag in Finder, so the application can immediately know the file extension even before the Radial HUD window appears.")

This audit could not verify that claim. It is the assumption on which the PRD's architecture is built, and it must be treated as unproven until Phase 3 produces executable evidence.

### What the repository contributes

**Nothing.** `src-tauri/src/main.rs:387-405` contains a macOS interceptor whose two methods are:

```rust
fn start_listening(&self, _on_trigger: ...) -> Result<()> {
    // comments describing what "the actual implementation" would do
    Ok(())
}

fn inspect_active_drag_files(&self) -> Result<Vec<PathBuf>> {
    // comment asserting the pasteboard claim
    Ok(Vec::new())
}
```

The declared macOS crates (`core-graphics`, `objc2`, `objc2-foundation`, `objc2-app-kit`) have **zero code references**. There is therefore **no existing evidence, in any form, about whether the approach works**.

---

## 1. Apple Silicon Assumptions

| Assumption | Status | Note |
|---|---|---|
| Target triple is `aarch64-apple-darwin` | OBSERVED | Only installed target; matches host |
| All native dependencies compile from source for ARM64 | PLAUSIBLE | `libwebp-sys`, `zstd-sys`, `bzip2-sys`, `lzma-sys` vendor C sources and build with local clang; no x86_64 binary blobs were identified in the lockfile |
| No Rosetta 2 translation required | PLAUSIBLE | Host toolchain is native ARM64 |
| Apple Silicon is not a feasibility constraint for drag interception | INFERRED | The relevant APIs (Core Graphics, AppKit) are architecture-neutral; ARM64 affects build, not API semantics |
| `objc2` 0.5 and 0.6 both compile on ARM64 | OBSERVED (in lock) | Both majors are resolved; whether the project's pinned 0.5.3 bindings expose the needed AppKit symbols is UNVERIFIED |

**Assessment:** Apple Silicon is **not** expected to be a source of risk for the drag-interception problem. The risk is entirely in API semantics and TCC permissions, which behave the same on Intel and ARM64. This is a useful de-risking observation: the hardest problem is platform-universal, so an Intel Mac would not serve as an easier test bed.

---

## 2. Native API Analysis

### 2.1 Core Graphics event taps (`CGEventTap`)

| Property | Assessment | Status |
|---|---|---|
| Purpose | Observe or filter system input events globally, including from other processes | PROVEN (documented) |
| Relevant event types | `kCGEventLeftMouseDragged`, `kCGEventLeftMouseDown`, `kCGEventLeftMouseUp`, `kCGEventFlagsChanged`, `kCGEventMouseMoved` | PROVEN (documented) |
| Tap placement | `kCGHIDEventTap` (earliest), `kCGSessionEventTap`, `kCGAnnotatedSessionEventTap` (latest) | PROVEN (documented) |
| Modes | `kCGEventTapOptionListenOnly` (observe) vs `kCGEventTapOptionDefault` (observe and modify/suppress) | PROVEN (documented) |
| Requires a CFRunLoop on the tap's thread | Yes — the tap delivers callbacks via a run loop source | PROVEN (documented) |
| Requires TCC authorisation | **Yes, in practice.** An unauthorised process receives a NULL tap or an immediately-disabled tap | PLAUSIBLE — exact permission and failure mode must be verified |
| Can detect "mouse button held and moving" | Yes — `kCGEventLeftMouseDragged` fires only while a button is held | PROVEN (documented) |
| Can detect modifier state | Yes — `CGEventGetFlags` on any event, including mouse events | PROVEN (documented) |
| Can identify the **drag source application** | Not directly from the event. Would require `NSWorkspace`/`CGWindowListCopyWindowInfo` correlation | HYPOTHESIS |
| Can determine **whether the drag contains files** | **No.** The event carries no payload | KNOWN-BAD for this API alone |
| Can obtain **file URLs** | **No.** | KNOWN-BAD for this API alone |

**Critical distinction (the one the PRD blurs):**

> A `CGEventTap` can tell you *that* a mouse drag is occurring and *which modifiers are held*. It **cannot** tell you *what* is being dragged. These are categorically different capabilities requiring different APIs.

`PRD.md:138` conflates them by describing detection and payload inspection as two steps of one mechanism. They are not. Detection is a Core Graphics problem; payload acquisition is a pasteboard/drag-destination problem. The architecture must treat them as independent subsystems with independent failure modes.

### 2.2 Drag pasteboard (`NSPasteboardNameDrag`)

| Property | Assessment | Status |
|---|---|---|
| Existence of a global drag pasteboard | Yes. `NSPasteboardNameDrag` (Swift: `.drag`), documented in AppKit; the older `NSDragPboard` name is deprecated | PROVEN (documented) |
| Obtainable via `[NSPasteboard pasteboardWithName:NSPasteboardNameDrag]` | Yes, the API exists | PROVEN (documented) |
| Populated with `public.file-url` during a Finder file drag | **The PRD asserts this. It is the load-bearing assumption of the whole design.** | **HYPOTHESIS** |
| Readable by a *different* process during an active drag | Not guaranteed. Pasteboard reads are serviced by `pboard`, which may need to call back into the owning application | **HYPOTHESIS — highest-risk unknown** |
| Read completes without blocking the reader | Unknown. The drag source's main thread is inside `NSDraggingSession`'s modal tracking loop while dragging | **UNVERIFIED — could be the project-killer** |
| Works for all drag sources | **No.** Drags using `NSFilePromiseProvider` (used by some apps, and by Mail/Photos for certain exports) expose promises, not URLs | **KNOWN-BAD for a subset** |
| Thread safety of `NSPasteboard` access | AppKit generally requires main-thread UI access; `NSPasteboard` is commonly used off-main but this is not something to assume | UNVERIFIED |
| Permission required to read | Likely none for the pasteboard itself (pasteboards are a shared IPC surface), but this must be confirmed | UNVERIFIED |

**Why this is the project's central risk.** Three distinct failure modes are possible, and all three are fatal to the "zero-click" premise as described:

1. **Not populated:** the drag pasteboard may not contain `public.file-url` for Finder drags, or may be populated only at drop time.
2. **Populated but unreadable:** the pasteboard may be readable only by the drag destination, or reads may be refused for non-destination processes.
3. **Populated, readable, but blocking:** the read may hang until the drag completes, which would freeze the HUD at exactly the wrong moment.

None of these can be distinguished by reading source code. **Only a native experiment can.**

### 2.3 Drag destination protocols (`NSDraggingDestination`)

| Property | Assessment | Status |
|---|---|---|
| A view can register for dragged types via `registerForDraggedTypes:` | Yes | PROVEN (documented) |
| `draggingEntered:` is called when a drag enters the view's bounds, **before** the drop | Yes — this is the core of the mechanism | PROVEN (documented) |
| `NSDraggingInfo.draggingPasteboard` is available inside `draggingEntered:` | Yes | PROVEN (documented) |
| File URLs can be read at `draggingEntered:` time | Yes — this is the standard, supported way to inspect a drag before the drop | PROVEN (documented) |
| Requires the window to be under the cursor and not click-through | Yes — `ignoresMouseEvents = true` prevents drag delivery | PROVEN (documented) |
| Requires any TCC permission | No — receiving a drop is normal, unprivileged application behaviour | PLAUSIBLE |
| Grants sandbox file access to dropped items | Yes — drag-and-drop conveys a security-scoped entitlement to the dropped file | PROVEN (documented) |

**This is the strongest technical foundation available.** `draggingEntered:` receiving `NSDraggingInfo` with a populated pasteboard is exactly the supported mechanism for inspecting a drag before it is dropped. It is how every well-behaved macOS drop target works.

**The catch:** this only fires when the cursor is *inside* the destination view. That means the HUD window must already be positioned under the cursor. Which means something else must first detect the drag and position the window. So Approaches A and B are **not alternatives — they are two halves of one solution**:

```text
CGEventTap (detect drag + modifier)  →  position & show HUD window under cursor
                                                    ↓
                                    draggingEntered: (read payload, render wheel)
                                                    ↓
                                    performDragOperation: (execute action)
```

This composed architecture is the most plausible design. It is also strictly more complex than the PRD's single-mechanism description, and it inherits the failure modes of both halves.

### 2.4 AppKit event monitors (`NSEvent.addGlobalMonitorForEvents`)

| Property | Assessment | Status |
|---|---|---|
| Exists and can observe `leftMouseDragged`, `flagsChanged` | Yes | PROVEN (documented) |
| Requires Accessibility or Input Monitoring permission | Yes — global monitors are gated by TCC | PROVEN (documented) |
| Cannot modify or suppress events | Correct — global monitors are observe-only by design | PROVEN (documented) |
| Requires the app to be running with an NSApplication event loop | Yes | PROVEN (documented) |
| Simpler than a raw `CGEventTap` | Yes — no CFRunLoop management, no manual tap re-enable | PLAUSIBLE |
| Carries any drag payload | **No** | KNOWN-BAD |

**Assessment:** `NSEvent` global monitors are a **lower-risk substitute for the detection half** of the architecture. They avoid manual `CGEventTap` lifecycle management (tap timeouts, `kCGEventTapDisabledByTimeout` re-enabling, run-loop plumbing) at the cost of one fewer capability (no event suppression, which this design does not need). This should be the **preferred detection mechanism for the Phase 3 spike**, with `CGEventTap` as a fallback if monitors prove insufficient.

### 2.5 Accessibility API (`AXUIElement`)

| Property | Assessment | Status |
|---|---|---|
| Can query the focused application and its UI tree | Yes | PROVEN (documented) |
| Can determine that Finder has a selection | Yes, via `AXSelectedChildren` on the Finder's browser element | PLAUSIBLE |
| Can read the *selected* files' URLs while dragging | Unlikely to be reliable mid-drag; selection state during a drag is transient | HYPOTHESIS |
| Requires Accessibility permission | Yes, mandatorily | PROVEN (documented) |
| Suitable as a primary mechanism | No — fragile, Finder-version-dependent, and slow | INFERRED |

**Assessment:** the Accessibility API is a **useful diagnostic tool for the Phase 3 spike** (to confirm what Finder believes is being dragged) but is **not** a viable primary mechanism. It is brittle across Finder versions and would not generalise to other file managers.

---

## 3. Finder Drag-and-Drop Feasibility

### 3.1 The seven sub-problems, assessed independently

The PRD treats mid-drag interception as one capability. It is at least seven, each with its own feasibility:

| # | Sub-problem | Mechanism | Feasibility | Status |
|---|---|---|---|---|
| 1 | Detect that a drag is happening | `CGEventTap` or `NSEvent` global monitor on `leftMouseDragged` | **High** | PLAUSIBLE |
| 2 | Identify the drag source application | Correlate with `NSWorkspace.frontmostApplication` or window list | **Medium** | HYPOTHESIS |
| 3 | Determine whether the drag contains files | Only via pasteboard types or `NSDraggingInfo` | **Medium** | UNVERIFIED |
| 4 | Obtain valid file URLs | Drag pasteboard **or** `draggingEntered:` | **Low–Medium** | **UNVERIFIED — critical** |
| 5 | Intercept the drag **without destroying its lifecycle** | Non-activating, click-through-aware overlay | **Medium** | HYPOTHESIS |
| 6 | Display an actionable overlay **before release** | Show window at cursor while button held | **Medium–High** | PLAUSIBLE |
| 7 | Receive the final drop at the selected target | `performDragOperation:` on the HUD | **High** | PROVEN (documented) |

**Sub-problem 4 is the gate.** If the payload cannot be obtained before the drop, the entire "zero-click, wheel-appears-mid-drag showing the correct formats" experience degrades to "wheel appears, but formats resolve only on drop". That is a materially different product.

**Sub-problem 5 is the subtle one.** Showing a window while a drag is in progress risks:
- **Activation:** if the app becomes active/key, Finder may cancel the drag.
- **Focus theft:** the user's drag would be interrupted, which is worse than not shipping the feature.
- **Event capture:** an `ignoresMouseEvents = false` window under the cursor will intercept the drag, which is *intended* for the drop but must not happen prematurely.

Mitigations exist (`NSPanel` with `.nonactivatingPanel`, `canBecomeKey = false`, `LSUIElement`/accessory activation policy) but their exact combination under a live drag is **UNVERIFIED**.

### 3.2 Documented obstacles to the naive approach

| Obstacle | Consequence | Status |
|---|---|---|
| **File promises** (`NSFilePromiseProvider`): some drags convey promises, not URLs | Those drags cannot be inspected before drop; must fall back to drop-time resolution | KNOWN-BAD (partial coverage) |
| **`⌘`-drag on macOS moves files** — this is Finder's own built-in behaviour | Using ⌘ as the File Tools trigger (PRD §3.1) **collides with a destructive Finder operation**. A user pressing ⌘ during a drag may have already initiated a move | **KNOWN-BAD for the PRD's mapping** |
| **`⌥`-drag on macOS duplicates files** | Same class of collision for the PRD's `⌥+⇧` File Tools trigger | **KNOWN-BAD for the PRD's mapping** |
| **`⌃`-drag** opens a context menu in some contexts | May interfere with the File Actions trigger | PLAUSIBLE |
| **`⇧`-drag constrains movement to one axis** in some apps | Least harmful of the four, but non-zero | PLAUSIBLE |
| Drags across Spaces / full-screen apps | Overlay window may not appear on the active Space without correct collection behaviour | UNVERIFIED |
| Multi-display coordinate spaces | `CGEventGetLocation` returns global display coordinates; window positioning requires per-display conversion | PLAUSIBLE (solvable, but must be handled) |

### 3.3 The modifier-collision problem, stated plainly

The PRD's macOS mapping is:

| Wheel | PRD trigger | Finder's native meaning of that modifier during a drag |
|---|---|---|
| Convert Formats | `⇧` Shift | Constrains drag to one axis |
| File Tools | `⌘` **or** `⌥+⇧` | **`⌘` = MOVE the file** (destructive); `⌥` = DUPLICATE the file |
| File Actions | `⌃` Control | Context menu in some contexts |

**This is a genuine product-design conflict, not an implementation detail.** `PRD.md:52` assigns `⌘` to the File Tools wheel. On macOS, holding `⌘` while dropping in Finder **moves** the item rather than copying it. A user who presses `⌘` mid-drag to open the Tools wheel, then decides to cancel and drop in Finder normally, may have silently converted a copy into a move.

This must be resolved before Phase 4. Options:

1. **Remap away from `⌘` and `⌥` entirely** — e.g. use `⇧`, `⌃`, and a double-tap or held-space scheme.
2. **Keep the mapping but warn** — unacceptable for a "non-destructive" product.
3. **Intercept and suppress the modifier's Finder effect** — requires a filtering `CGEventTap` (not listen-only), which raises permission and safety stakes considerably and is fragile.
4. **Accept the collision** — contradicts PRD §6's non-destructive guarantee.

**Recommendation:** treat option 1 as the default and document the deviation. This is a case where the PRD's stated mapping should not be implemented as written.

---

## 4. Event Monitoring: What Can and Cannot Be Established Statically

### 4.1 Establishable by inspection (already done)

| Question | Answer | Basis |
|---|---|---|
| Does the repository contain any event-monitoring code? | No | `main.rs:387-453` contains only comments and `Ok(())` |
| Are the required crates declared? | Yes, but unused | `Cargo.toml:59-62` |
| Does the code distinguish "mouse activity" from "file drag"? | It does not attempt to; the stubs return empty vectors | `main.rs:400-404` |
| Is any overlay window created? | No | No `tauri` reference in `main.rs` |
| Is any drag destination registered? | No | No `NSDraggingDestination`, `registerForDraggedTypes`, or Tauri drag-drop handler anywhere |

### 4.2 Requires a native proof of concept

| Question | Why static analysis cannot answer it |
|---|---|
| Is the drag pasteboard populated with `public.file-url` at drag start? | Depends on undocumented Finder/AppKit runtime behaviour |
| Can a non-destination process read it during an active drag? | Depends on `pboard` server policy and drag-source responsiveness |
| Does the read block until drop? | Depends on synchronous IPC behaviour under a modal drag loop |
| Does showing a window cancel the drag? | Depends on activation policy interaction with `NSDraggingSession` |
| Which TCC permission is actually required, and what is the failure mode? | Depends on macOS 15.6 TCC policy; the exact gate differs between listen-only taps and keyboard taps |
| Does `draggingEntered:` fire reliably when the window appears under an in-flight drag? | Requires live testing — the window appears *after* the drag began, which is an unusual sequence |
| Do file-promise drags appear, and how do they present? | Requires testing against specific source apps |
| Do modifier keys remain detectable while the drag source holds the event loop? | Requires live testing |

### 4.3 The blocking question

> **Can the HUD window, created and positioned *after* a drag has already begun, receive `draggingEntered:` for that in-flight drag?**

This is subtler than it first appears. In the normal case, a window exists before the drag starts, so the drag naturally enters it. Here, the window appears *under an already-moving drag*. Whether AppKit re-evaluates the drag's current window and delivers an enter event for a newly-shown window is **UNVERIFIED**.

If it does **not** fire until the cursor moves into the window from outside, the UX becomes: press modifier → HUD appears → user must jiggle the mouse to arm it. That is a degraded but potentially acceptable experience. If it **never** fires, Approach B collapses entirely.

**This question alone justifies the Phase 3 spike.**

---

## 5. Pasteboard Limitations

| Limitation | Detail | Impact |
|---|---|---|
| Drag pasteboard is transient | Exists only during a drag; contents are cleared when the drag ends | Must read during the drag; no caching after the fact |
| Ownership by source app | The source provides data on demand; a slow or blocked source stalls the reader | Could cause HUD latency spikes |
| Multiple items | `NSDraggingInfo`/pasteboard can hold many URLs; enumeration semantics must be handled | Batch support depends on this working |
| Promises vs URLs | `NSFilePromiseProvider` drags expose no URLs pre-drop | Partial coverage; needs a fallback path |
| Sandbox access | Outside a drop, a sandboxed app cannot read arbitrary user files even with the URL | The URL alone may be insufficient; security-scoped bookmarks or the drop grant may be required |
| Stale payload risk | A cached path may no longer be valid at execution time | Must re-validate before acting |
| No reliable "drag started/ended" signal | Taps observe motion, not session boundaries | State machine must infer session edges (see A7) |

**Consequence for architecture:** the payload must be treated as **advisory and perishable**. The HUD can use it to choose which slices to show, but the actual file operation must be performed on **the paths delivered by the drop**, not on paths cached at drag start. This is both a correctness and a security requirement.

---

## 6. Overlay Feasibility

### 6.1 Required overlay properties

| Property | Requirement source | Mechanism | Feasibility |
|---|---|---|---|
| Visible during an active Finder drag | PRD §2.1 | Non-activating window shown at cursor | PLAUSIBLE |
| Transparent background | PRD §4.2 | `transparent: true` + `macOSPrivateApi: true` | PLAUSIBLE — Tauri supports it; requires the private API flag |
| Frameless, no shadow | PRD §4.2 | `decorations: false`, `shadow: false` | PROVEN |
| Always on top | PRD §4.2 | `alwaysOnTop: true` | PROVEN |
| Does not appear in Dock/taskbar | PRD §2.1 | `skipTaskbar` + accessory activation policy | PLAUSIBLE |
| Accepts drag-enter | This assessment | Must **not** be click-through; must register for dragged types | PROVEN (documented) |
| Does not steal focus | This assessment | `NSPanel` non-activating style / `canBecomeKey = false` | HYPOTHESIS — Tauri does not expose this directly |
| Closes on drag cancellation | PRD §2.1 | Must observe drag end; no clean API signal | HYPOTHESIS |
| Handles multiple displays | PRD implied | Per-display coordinate conversion | PLAUSIBLE |
| Retina-correct | PRD implied | `scale_factor` handling | PLAUSIBLE |
| Renders at 60/120 Hz | PRD §6 | WKWebView compositing | UNVERIFIED |

### 6.2 The core tension

There is a direct conflict between two required properties:

- **Click-through** (`ignoresMouseEvents = true`) is what normally keeps an overlay from interfering with the user's drag.
- **Drag destination** requires the opposite — the window must receive mouse/drag events.

A click-through HUD **cannot** receive a drop. A drop-receiving HUD **will** intercept the drag as soon as the cursor enters it.

**This is not a bug to be worked around — it is the intended mechanism.** The design is: the HUD appears under the cursor and *becomes* the drop target. The user's release lands on the HUD, which is exactly what "drop-to-execute" means. The risk is that this happens **too early** — before the wheel has rendered — causing the user to drop onto a blank window.

Mitigation: keep the window click-through until the wheel has rendered, then disable click-through. Toggling `ignoresMouseEvents` mid-drag may itself disturb the drag session. **UNVERIFIED.**

### 6.3 Focus and activation risks

| Risk | Consequence | Mitigation | Status |
|---|---|---|---|
| App activation cancels the drag | Feature unusable | Accessory activation policy + non-activating panel | HYPOTHESIS |
| WebView steals first responder | Keyboard events misrouted | Keep HUD non-key | HYPOTHESIS |
| Overlay appears on wrong Space | HUD invisible | `collectionBehavior` including `.canJoinAllSpaces` | PLAUSIBLE |
| Overlay behind full-screen apps | HUD invisible | Same collection behaviour + window level | PLAUSIBLE |
| Tauri window cannot be made non-activating | Architectural blocker | May require raw AppKit manipulation via `objc2` on the `NSWindow` handle | **UNVERIFIED — architectural risk** |

That last row matters. Tauri v2 does expose the underlying window handle, so raw AppKit calls are possible. But whether the required combination (`nonactivatingPanel`, `canBecomeKey = false`, `level = .popUpMenu`, `ignoresMouseEvents` toggling) can be applied *after* Tauri has configured the window, without breaking Tauri's own assumptions, is unknown.

---

## 7. Permission Requirements

Assessed per API operation. **No permission was requested, inspected, or modified during Phase 0.**

| Permission (TCC service) | Required for | Triggering API | Mandatory? | Status |
|---|---|---|---|---|
| **Accessibility** (`kTCCServiceAccessibility`) | Global mouse event observation; UI automation | `CGEventTapCreate` for mouse events; `AXUIElement` queries; `NSEvent.addGlobalMonitorForEvents` | **Likely yes** for detection | PLAUSIBLE |
| **Input Monitoring** (`kTCCServiceListenEvent`) | Observing keyboard events globally | `CGEventTap` on keyboard event types | Possibly avoidable — modifier state is carried in mouse event flags (`CGEventGetFlags`) | UNVERIFIED |
| **Screen Recording** (`kTCCServiceScreenCapture`) | Capturing screen content | `CGWindowListCreateImage`, `SCStream` | **No** — not needed for this design | PROVEN not required |
| **Automation / Apple Events** (`kTCCServiceAppleEvents`) | Scripting Finder | `NSAppleScript`, `OSAScript` | Only if an AppleScript fallback is chosen | Conditional |
| **Files and Folders** | Reading arbitrary user files | Direct filesystem access | **No** if files arrive via drop; **yes** if read from cached URLs outside a drop | Conditional |
| **Full Disk Access** | Accessing protected locations | — | **No** | INFERRED |
| **App Sandbox** | MAS distribution | `com.apple.security.app-sandbox` entitlement | Only if distributing via Mac App Store | Conditional |
| **Hardened Runtime** | Notarised direct distribution | Build setting | **Yes** for `.dmg` distribution outside MAS | INFERRED |

### 7.1 Important nuance: drag-and-drop grants file access

When a user drops a file onto a sandboxed application, macOS grants that application access to the dropped file. This is a **significant architectural advantage of Approach B**: the HUD-as-drop-target design obtains both the payload *and* the access grant in one operation, with no Files-and-Folders permission needed.

By contrast, reading a path from the drag pasteboard and then trying to open it may fail in a sandbox, because the pasteboard read does not convey an access grant.

**This asymmetry favours the drop-destination architecture over the pasteboard-reading architecture**, and is a strong argument for designing around `draggingEntered:` rather than around `NSPasteboard`.

### 7.2 What must be verified in Phase 3

| Question | Method |
|---|---|
| Which TCC permission is required for a listen-only mouse tap on macOS 15.6? | Attempt tap creation with and without the permission; observe NULL return / `kCGEventTapDisabledByUserInput` |
| Can modifier state be obtained from mouse events alone (avoiding Input Monitoring)? | Read `CGEventGetFlags` on `kCGEventLeftMouseDragged` |
| Does the app need Accessibility for `NSEvent` global monitors? | Attempt registration; observe whether events arrive |
| Does a sandboxed build behave differently? | Only if MAS distribution is chosen |
| What is the user-facing experience of the permission prompt? | Requires manual observation |

**Note:** Accessibility permission is a *significant* product decision. A file converter that demands Accessibility access will face user trust friction and Mac App Store review scrutiny. The PRD does not acknowledge this cost anywhere.

---

## 8. Competing Implementation Approaches

Four approaches are assessed. **None is proven.** All require Phase 3 evidence.

### Approach A — Global event monitoring with a contextual overlay

Detect drag + modifier via `CGEventTap`/`NSEvent`; read payload from the drag pasteboard; render HUD in an overlay window; execute on release.

| Criterion | Assessment |
|---|---|
| macOS compatibility | macOS 10.13+ for the pasteboard name; taps available far earlier |
| Finder integration | Detection works; payload acquisition is the unresolved question |
| Mid-drag payload access | **Unverified — depends entirely on whether the drag pasteboard is readable cross-process during a drag** |
| Required permissions | Accessibility almost certainly; possibly Input Monitoring |
| Expected UX fidelity | Highest if it works — exactly the PRD's vision |
| Tauri integration complexity | Medium: needs raw AppKit window manipulation + a CFRunLoop thread |
| Security implications | High: global input observation is a powerful capability; App Store review risk |
| Main technical uncertainty | Whether the payload is readable at all, and whether reads block |
| Required Phase 3 experiment | Pasteboard readability probe under a live Finder drag |

### Approach B — AppKit-managed overlay registered as a drag destination

Position a pre-existing (or freshly shown) window under the cursor; read `NSDraggingInfo` in `draggingEntered:`; render wheel; execute in `performDragOperation:`.

| Criterion | Assessment |
|---|---|
| macOS compatibility | Fully supported, long-standing API |
| Finder integration | Excellent — this is the sanctioned mechanism |
| Mid-drag payload access | **High confidence** — `draggingEntered:` is documented to fire before drop with a populated pasteboard |
| Required permissions | Likely **none** for the drop itself; Accessibility still needed for the *detection* half |
| Expected UX fidelity | High, but payload resolves only once the cursor is inside the HUD |
| Tauri integration complexity | Medium–High: requires a custom `NSView` subclass or Tauri's drag-drop API plus window-level control |
| Security implications | **Low** — normal application behaviour; best App Store posture; conveys sandbox access grants |
| Main technical uncertainty | Whether `draggingEntered:` fires for a window shown *after* the drag began |
| Required Phase 3 experiment | Show-window-mid-drag test; observe whether enter fires and when |

### Approach C — Dedicated native interaction module (Rust + AppKit/ObjC interop)

A separate `objc2`-based module owning the overlay window, drag destination, and event tap, with Tauri owning only the settings/progress windows.

| Criterion | Assessment |
|---|---|
| macOS compatibility | Full |
| Finder integration | As A or B, depending on internal design |
| Mid-drag payload access | Inherits A or B's uncertainty |
| Required permissions | Inherits A's |
| Expected UX fidelity | Potentially highest — no WebView latency in the HUD path |
| Tauri integration complexity | **High** — two windowing systems, two event loops, shared state across FFI |
| Security implications | Same as A/B plus increased unsafe-code surface |
| Main technical uncertainty | Event-loop coexistence between `tao`/`wry` and a custom AppKit layer; `objc2` 0.5 vs 0.6 duplication |
| Required Phase 3 experiment | Not first — only justified after A/B semantics are known |

**Assessment:** Approach C is architecturally clean but premature. It should be **deferred until A and B are measured**. Adopting it now would add two-windowing-system complexity before the basic API semantics are even confirmed.

### Approach D — User-triggered fallback (hotkey or persistent drop target)

Abandon mid-drag interception. Instead: a global hotkey opens the wheel for the current Finder selection, or a small persistent drop target accepts files.

| Criterion | Assessment |
|---|---|
| macOS compatibility | Full |
| Finder integration | Good for the hotkey path (reads Finder's selection); excellent for the persistent-target path |
| Mid-drag payload access | Not needed — the payload arrives at drop time, or is read from Finder's selection |
| Required permissions | Hotkey path: Accessibility (to read Finder's selection) or a registered global hotkey (no permission). Target path: **none** |
| Expected UX fidelity | **Lower** — not "zero-click"; requires an extra gesture |
| Tauri integration complexity | **Low** — ordinary window + global shortcut plugin + drag-drop handler |
| Security implications | **Lowest** |
| Main technical uncertainty | Minimal — all mechanisms are well-trodden |
| Required Phase 3 experiment | Not needed; this is the known-good baseline |

**Assessment:** Approach D is **not a failure mode — it is the insurance policy.** It should be prototyped early (it is cheap) so that the product has a shippable interaction model even if A and B both fail. It also serves as a useful control during Phase 3 testing: if D works and A does not, the problem is isolated to the interception layer.

### 8.1 Recommended sequencing

```text
Phase 3 spike (single native test app, no Tauri):
  1. Build Approach D first        → guaranteed baseline, low cost
  2. Probe drag pasteboard (A)     → answers the critical unknown
  3. Probe draggingEntered: (B)    → answers the second unknown
  4. Compare; only then decide architecture

Do not adopt Approach C until 2 and 3 have produced data.
```

**Do not commit the product architecture to Approach A on the strength of the PRD's assertion.** The PRD asserts the pasteboard claim without evidence; the repository repeats it in a comment without evidence. That is one unverified claim echoed twice, not two confirmations.

---

## 9. Phase 3 Proof-of-Concept Design

A minimal native test harness. **Not to be implemented in Phase 0.** Deliberately *not* built inside Tauri, so that Tauri's event loop cannot confound the results.

### 9.1 Harness shape

- A standalone macOS app (Swift or Rust+`objc2`; Swift is faster to iterate for the spike and imposes no commitment on the product).
- Two independent probes that can be toggled:
  - **Probe 1 (pasteboard):** on drag detection, attempt to read `NSPasteboardNameDrag`, log types, log `public.file-url` contents, log elapsed time, log whether the call blocked.
  - **Probe 2 (drop destination):** show a window under the cursor on drag detection, register for `public.file-url`, log every `draggingEntered:`/`draggingUpdated:`/`prepareForDragOperation:`/`performDragOperation:` with timestamps.
- Structured logging to a file, with timestamps at millisecond resolution.
- Manual instrumentation to record perceived latency.

### 9.2 Test matrix

| # | Scenario | What it establishes | Automatable? |
|---|---|---|---|
| T-01 | Single file drag from Finder | Baseline: does detection fire, does payload resolve | No — interactive |
| T-02 | Multi-file drag from Finder | Batch payload enumeration | No — interactive |
| T-03 | Drag containing folders | Directory payload handling | No — interactive |
| T-04 | Modifier pressed **after** drag begins | The actual product trigger condition | No — interactive |
| T-05 | Modifier released during drag | State transition back to idle | No — interactive |
| T-06 | Drag cancelled (Esc) | Clean teardown; no stuck overlay | No — interactive |
| T-07 | Drop on the designated overlay target | `performDragOperation:` fires; paths received | No — interactive |
| T-08 | Drag from an unsupported source (e.g. a browser, an app using file promises) | Graceful degradation | No — interactive |
| T-09 | Drag across two displays | Coordinate correctness | No — interactive |
| T-10 | Paths with spaces and Unicode (e.g. `résumé 2026 – final.pdf`) | Encoding correctness | Partly — file creation automated |
| T-11 | Missing permissions (permission denied) | Failure mode is graceful, not a crash | No — requires manual TCC reset |
| T-12 | Payload unavailable until `draggingEntered:` | Confirms which mechanism is authoritative | No — interactive |
| T-13 | Finder still works normally after a cancelled interaction | No side effects on the OS | No — interactive |
| T-14 | Drag started, HUD shown, user continues to a different target | HUD must not have hijacked the drag | No — interactive |

### 9.3 Success / partial / failure definitions

**SUCCESS — Approach A viable (best case):**

- T-01, T-02, T-03: drag detected within 50 ms; payload resolved from the pasteboard within 100 ms; correct paths and count.
- T-04: modifier press after drag start triggers payload resolution.
- T-10: Unicode paths round-trip byte-identical.
- T-13: after cancellation, Finder behaves normally.
- No blocking observed on any pasteboard read.
- The HUD can be shown without cancelling the drag.

**SUCCESS — Approach B viable (strong case):**

- T-07: `performDragOperation:` fires and delivers correct paths.
- T-12: `draggingEntered:` fires with a populated pasteboard **without the user having to move the cursor out of and back into the window**.
- T-04: the window can be shown mid-drag and receive the enter event.
- Permissions: no Accessibility grant required for the drop path.

**PARTIAL — Degraded but shippable:**

- Payload resolves only at `draggingEntered:`, requiring the cursor to enter the HUD (i.e. the wheel appears with generic slices, then narrows once armed).
- OR: the HUD must be pre-positioned rather than cursor-following.
- OR: only some drag sources work (URLs yes, file promises no).
- OR: an extra mouse movement is required to arm the wheel.

**FAILURE — Architectural redesign required:**

- The drag pasteboard is not readable cross-process during a drag, **and**
- `draggingEntered:` does not fire for a window shown after drag start, **or** showing a window cancels the drag.
- OR: any required operation demands Accessibility permission that the target distribution channel forbids.
- In this case, fall back to **Approach D** and revise the PRD's interaction model.

### 9.4 Explicit non-goals for the Phase 3 spike

- No Tauri integration.
- No conversion logic.
- No visual design polish.
- No performance optimisation.
- No Windows/Linux work.
- No App Store submission.

The spike answers *feasibility questions*, nothing else. Its output is a written findings report, not a product.

---

## 10. Key Unanswered Questions

Ranked by architectural consequence. All are UNVERIFIED.

| # | Question | Consequence if the answer is unfavourable | Test |
|---|---|---|---|
| Q-01 | Is `public.file-url` present on the drag pasteboard **at drag start** for Finder drags? | PRD §4.1's mechanism is wrong; payload must come from the drop | T-01 |
| Q-02 | Can a **different process** read the drag pasteboard during an active drag? | Approach A collapses | T-01 |
| Q-03 | Does that read **block** until drop? | HUD freezes at the critical moment | T-01 timing |
| Q-04 | Does `draggingEntered:` fire for a window shown **after** the drag began? | Approach B requires pre-positioning or cursor re-entry | T-04, T-12 |
| Q-05 | Does showing a window **cancel** the Finder drag? | Feature unusable | T-14 |
| Q-06 | Which TCC permission does a listen-only mouse tap actually require on macOS 15.6? | Determines the product's permission story and App Store viability | T-11 |
| Q-07 | Can modifier state be read from mouse events, avoiding Input Monitoring? | Reduces permission surface | T-04 |
| Q-08 | Can a Tauri window be made non-activating and drag-receptive simultaneously? | May force Approach C | Spike extension |
| Q-09 | How do file-promise drags present, and can they be handled? | Partial coverage; needs a fallback message | T-08 |
| Q-10 | What is the real end-to-end latency from modifier press to painted wheel? | PRD's 16 ms target may be unattainable through a WebView | Instrumented build |
| Q-11 | Does the `⌘`/`⌥` collision with Finder's move/duplicate cause user-visible harm? | PRD §3.1 mapping may need to change | T-14 |
| Q-12 | Does the design work when the drag originates from a non-Finder file manager? | PRD claims cross-manager support; likely narrower | T-08 |

---

## 11. Feasibility Verdict

**Overall: FEASIBLE IN PRINCIPLE, UNPROVEN IN PRACTICE, WITH ONE SERIOUS DESIGN CONFLICT.**

Positives, stated carefully:

- Receiving a drop with file URLs (`NSDraggingDestination` / `draggingEntered:` / `performDragOperation:`) is a **documented, supported, unprivileged mechanism**. This is the solid ground under the product.
- Detecting a mouse drag and reading modifier flags globally is **documented and widely practised**, at the cost of a TCC permission.
- Apple Silicon is not a factor in this problem.
- Tauri v2 can host transparent, always-on-top, frameless windows and exposes the native window handle for AppKit-level adjustment.

Negatives, stated plainly:

- **The PRD's payload mechanism is an unverified hypothesis.** The claim that the drag pasteboard exposes `public.file-url` from drag start, readable by another process, is the load-bearing assumption of the entire "zero-click" experience, and nothing in the repository or in Phase 0 inspection supports it. It may be true. It may not be. It must be tested.
- **The modifier mapping conflicts with Finder's own destructive semantics.** `⌘`-drag moves files. Assigning `⌘` to a wheel trigger on a product that guarantees non-destructiveness is a contradiction that must be resolved by design change.
- **A WebView-based HUD has an uncertain latency floor.** The PRD's 16 ms target, measured from modifier press to painted wheel, is aggressive for any WebView. This is unverified but should be expected to be the hardest performance number to hit.
- **Accessibility permission is a product cost the PRD does not acknowledge.** Requiring it will reduce adoption and complicate App Store review.

**The correct posture is: build Approach D first as a guaranteed baseline, then run the Phase 3 spike to determine whether A, B, or neither can deliver the intended experience.** Committing to Approach A on the strength of the PRD's prose would be building on an untested assumption.

---

*End of Artifact 4.*
