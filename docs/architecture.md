# rendercap Architecture

## Overview

rendercap solves the fundamental inefficiency in AI computer-use systems: converting rendered pixels back into the text that was already structured before rendering.

## Core Insight

```
Current (wasteful):   App → [DrawText] → GPU → pixels → screenshot → Vision model → text → Agent
rendercap (correct):  App → [▲ rendercap ▲] → (record text+pos) → GPU → pixels → Agent
                              ↓
                        Structured JSON
                        (no Vision model needed)
```

## Hook Layers

### Layer 1: Direct2D (Modern Windows Apps)

**Target**: `ID2D1DeviceContext::DrawText()` and `DrawTextLayout()`

These are the primary text rendering APIs for all modern Windows applications:
- Edge (Chromium uses Direct2D for its UI chrome)
- Office (Word, Excel, PowerPoint - all Fluent Design)
- WinUI3 / UWP apps
- Many custom Win32 applications using Direct2D

**Approach**: VTable hooking via MinHook

The COM vtable for `ID2D1DeviceContext` has these methods at fixed indices:
- `DrawText` → vtable index ~50
- `DrawTextLayout` → vtable index ~51

We replace the vtable entries with our proxy functions. The proxy:
1. Reads the string via `IDWriteTextFormat` or the raw WCHAR*
2. Reads the bounding rectangle from the `D2D1_RECT_F` parameter
3. Reads the font name via `IDWriteTextFormat::GetFontFamilyName()`
4. Forwards to the original `DrawText()`
5. Pushes the `CapturedText` struct to the IPC ring buffer

### Layer 2: GDI (Legacy Win32 Apps)

**Target**: `TextOutW()`, `ExtTextOutW()`

Classic Win32 controls, MFC apps, old .NET WinForms, common dialogs.

**Approach**: IAT hooking or MinHook detour

For `ExtTextOutW()`, the bounding rectangle is a direct parameter (`lprc`).
For `TextOutW()`, we compute the rect from `(x, y)` plus `GetTextExtentPoint32W()`.

Font info is obtained via `GetCurrentObject(hdc, OBJ_FONT)` → `GetTextFaceW()`.

### Layer 3: DirectWrite (Future)

**Target**: `IDWriteTextRenderer::DrawGlyphRun()`

For more fine-grained control. DirectWrite is the text layout engine that both
Direct2D and GDI ultimately use. Hooking at this level captures ALL text
rendering regardless of the upper-layer API.

## IPC: Shared Memory Ring Buffer

```
┌──────────────────────────────┐
│  Target Process              │
│  ┌────────────────────────┐  │
│  │ rendercap-hook.dll     │  │
│  │ ┌──────┐  ┌──────────┐│  │
│  │ │Hook  │→ │Shared Mem││  │
│  │ │Layer │  │Writer    ││  │
│  │ └──────┘  └──────────┘│  │
│  └────────────────────────┘  │
└──────────┬───────────────────┘
           │ memory-mapped
           ▼
┌──────────────────────────────┐
│  Consumer Process            │
│  ┌────────────────────────┐  │
│  │  rendercap CLI / lib   │  │
│  │  ┌───────────────────┐ │  │
│  │  │ Shared Mem Reader │→│  │→ JSON output
│  │  └───────────────────┘ │  │
│  └────────────────────────┘  │
└──────────────────────────────┘
```

### Design Rationale

**Shared memory over pipes/sockets:**
1. **Zero-copy**: No kernel transition for data — the producer writes, consumer reads from the same physical pages
2. **Lock-free**: Single-producer, single-consumer ring buffer with atomic head/tail pointers
3. **Crash-safe**: If the hooked process crashes, the consumer detects it by PID invalidation + timestamp gap

### Buffer Layout

- **Control Header** (64 bytes): magic, version, producer PID, frame counter, read/write offsets
- **Entry Buffer** (remainder): ring of variable-length entries, each prefixed by `[size:u32][type:u8][data]`

## Injection Mechanism

The `rendercap` CLI injects `rendercap-hook.dll` into the target process:

1. `OpenProcess(PROCESS_ALL_ACCESS, ...)` on target PID
2. `VirtualAllocEx()` for the DLL path string
3. `CreateRemoteThread()` → `LoadLibraryW(hook_dll_path)`
4. Hook DLL's `DllMain` calls `rendercap::init()` which:
   - Creates the shared memory mapping
   - Installs MinHook detours for D2D and GDI
   - Spawns a maintenance thread for health monitoring

## Integration with AI Agents

### cua-driver Integration (Primary Target)

As a cua-driver data source, `mode='rendercap'` would:
1. Inject rendercap into the target process
2. Read captured text from shared memory
3. Merge text data with the UIA tree (which provides roles, states, relationships)
4. Output a unified structured view: `"text=提交, role=Button, position=[100,200,160,230]"`

This replaces the Vision model step for text-heavy UIs entirely.

### UIA Fusion Algorithm

```
rendercap capture: text="提交", position=[100,200,160,230]
        +
UIA element:      role="Button", state="enabled", automation_id="btn_submit"
        │
        ▼
Fused result:     text="提交", role="Button", position=[100,200,160,230],
                  state="enabled", automation_id="btn_submit"
```

Fusion uses spatial matching: for each UIA element, find the rendercap text
entries whose bounding rectangles overlap significantly.

## Limitations

1. **No semantic roles**: rendercap knows text and position, not whether it's a button, link, or label — that's what UIA fusion provides
2. **Canvas/WebGL content**: Text rendered via DirectX shaders (e.g. game UI) won't be captured — need Layer 3 (DirectWrite) coverage
3. **Non-text elements**: Images, icons, and graphics are invisible to rendercap — UIA or pixel data still needed for those

## Future Directions

- **DirectWrite `DrawGlyphRun` hook**: Catches all text rendering paths
- **`.NET/WPF` interception**: WPF renders via `MilCore` which uses Direct3D — needs a different approach (UIElement tree reflection)
- **macOS support**: `CoreText` / `NSAttributedString` rendering hooks
- **Linux support**: `Pango` / `Cairo` text rendering hooks
