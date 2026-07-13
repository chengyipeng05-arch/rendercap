<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows-blue?style=flat-square" alt="Platform: Windows">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=flat-square" alt="Language: Rust">
  <img src="https://img.shields.io/badge/license-MIT%2FApache--2.0-green?style=flat-square" alt="License">
</p>

<h1 align="center">rendercap</h1>
<p align="center"><i>Read structured UI text before the GPU touches a single pixel.</i></p>

<p align="center">
  <b>rendercap</b> intercepts Windows rendering APIs (<code>Direct2D::DrawText</code>, <code>GDI::TextOut</code>)
  to extract <b>structured text + position data</b> from running applications —
  before the GPU rasterizes anything.
</p>

---

## The Problem

Every AI computer-use system today works like this:

```
App renders text → GPU outputs pixels → Screenshot API → 
Encode PNG → Cloud Vision model decodes pixels back to text → Agent acts
                                       ↑ This is absurd
```

The GPU renders text into pixels, then a 1.5-billion-parameter vision model reverse-engineers those pixels to figure out what text was there. **This is the wrong abstraction level for AI agents.**

**rendercap skips the entire pixel detour.** It reads the text rendering commands at the API level — before the GPU ever sees them — and exposes the data as structured JSON.

---

## How It Works

```
┌───────────────────────────────────────────────────────────┐
│  App calls DrawText("提交", font, size, rect=(100,200,…)) │
└─────────────────┬─────────────────────────────────────────┘
                  │
          ┌───────▼────────┐
          │    rendercap   │  intercepts the API call
          │  (MinHook DLL) │
          └───────┬────────┘
                  ├──→ Records: text="提交", position=[100,200,160,230],
                  │              font_size=14, hwnd=0x...  ✅ structured
                  │
                  └──→ Passes through to real DrawText
                       (GPU renders normally — zero visual impact)
```

### Two Hook Layers

| Layer | API | Covers |
|-------|-----|--------|
| **Direct2D** | `ID2D1RenderContext::DrawText`, `DrawTextLayout` | Modern Windows: Edge, Office, WinUI3, Fluent Design apps |
| **GDI** | `TextOutW`, `ExtTextOutW` | Legacy: classic Notepad, old Win32 controls, some dialog boxes |

### Output

```json
{
  "captures": [
    {
      "text": "提交",
      "position": [100, 200, 160, 230],
      "font_name": "微软雅黑",
      "font_size": 14.0,
      "hwnd": 72158,
      "process_id": 12345,
      "frame_id": 892
    },
    {
      "text": "订单号: 2024-08-15-0032",
      "position": [100, 260, 350, 280],
      "font_name": "Consolas",
      "font_size": 11.0,
      "hwnd": 72158,
      "process_id": 12345,
      "frame_id": 892
    }
  ]
}
```

---

## Why This Matters for AI Agents

| Approach | Latency | Text Accuracy | Semantic Role | Cost |
|----------|---------|---------------|---------------|------|
| Screenshot → Vision model | **800–2500ms** | Good, but hallucinates CJK | Excellent | $ per API call |
| Accessibility Tree (UIA) | **5–50ms** | ✅ exact | ✅ role + state | Free |
| **rendercap** | **< 1ms** | ✅ exact (original Unicode) | ❌ text+position only | **Free** |
| rendercap + UIA fusion | **5–50ms** | ✅ exact | ✅ state + role | Free |

**rendercap is not a replacement for UIA — it's the missing piece.** UIA provides semantic roles and states but often misses text content (especially in browser pages, custom controls). rendercap fills that gap with zero-cost text extraction.

---

## Architecture

```mermaid
flowchart LR
    subgraph Target["Target Process (injected)"]
        D2D[Direct2D DrawText] --> RH[Hook Layer]
        GDI[GDI TextOut] --> RH
        RH --> SH[Shared Memory Ring Buffer]
    end
    
    subgraph Consumer["Consumer Process"]
        SH --> IPC[Shared Memory Reader<br/>/ Named Pipe]
        IPC --> Fusion[Merge with UIA Tree]
        Fusion --> JSON[JSON Output]
    end
    
    subgraph Agent["AI Agent"]
        JSON --> CUA[cua-driver / Hermes /<br/>any agent framework]
    end
```

---

## Why Contribute?

This project sits at the intersection of three hard problems:

1. **Windows internals**: API hooking, COM interception, process injection — deep platform work
2. **AI agent infrastructure**: Building the data plane that lets AI see the screen without vision models
3. **Developer experience**: Making complex hooking reliable, debuggable, and safe

**If you've ever felt that "screenshot → Vision model" is a hack that shouldn't exist, you're not alone. This is the fix.**

---

## Getting Started (Development)

```bash
git clone https://github.com/YOUR_USERNAME/rendercap
cd rendercap
cargo build --release
```

Currently in early development. See `docs/architecture.md` and `CONTRIBUTING.md`.

---

## Project Status

🚧 **Pre-alpha.** Core hook infrastructure being built. Contributions welcome.

- [x] Project scaffold and architecture
- [ ] MinHook integration for Direct2D interception
- [ ] GDI `TextOutW` hook
- [ ] Shared memory IPC mechanism
- [ ] UIA tree fusion prototype
- [ ] cua-driver integration demo

---

## Related Work

- [cua-driver](https://github.com/trycua/cua) — Cross-platform desktop agent driver (rendercap's natural integration target)
- [MinHook](https://github.com/TsudaKageyu/minhook) — Minimalistic API hooking library for Windows
- [Microsoft Detours](https://github.com/microsoft/Detours) — Advanced hooking library

---

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) at your option.
