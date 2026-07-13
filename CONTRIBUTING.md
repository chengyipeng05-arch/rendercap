Contributions are welcome — this project needs people who understand Windows internals, COM, API hooking, or AI agent infrastructure equally.

## Quick Start

```bash
cargo build
```

## How to Contribute

### 🐛 Bug Reports & Feature Requests
Open an issue with `bug:` or `feat:` prefix. Include Windows version, target app, and reproduction steps.

### 💻 Code Contributions

1. Fork the repo
2. Create a feature branch (`git checkout -b feat/your-thing`)
3. Make changes (keep scope focused — one PR = one concern)
4. Test on at least one real Windows app
5. Open a PR

Good first issues are tagged `good-first-issue`.

## Coding Standards

- **Language**: Rust (we use `windows-rs` for Win32 APIs)
- **Safety**: All hook code must enumerate how it avoids crash-in-DllMain patterns
- **Logging**: Use `log` crate with `trace!` for hot-path hook calls
- **Testing**: Test hook logic by verifying text capture against known UIA snapshots

## Non-Goals

- Moving the OS cursor (this is the whole point)
- Keyloggers or user surveillance
- Stealing passwords from password fields
- Bypassing any security boundary (we hook public APIs, not kernel/driver interfaces)

## Design Philosophy

> The GPU shouldn't be a middleman between text and AI.

Hooking rendering APIs is inherently platform-specific and may feel "dirty" — but it's the *correct* abstraction level. Screenshot→Vision model pipelines are a workaround for not having the right API. rendercap is the right API.
