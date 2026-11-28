<div align="center">

<img src="src-tauri/icons/icon.png" width="120" alt="K-Switch logo" />

# K-Switch

**K-Switch like the Kaiserreich.**

Only the switch. Your config files stay yours.

[![Latest release](https://img.shields.io/github/v/release/Sakyvo/k-switch?label=release&color=000000)](https://github.com/Sakyvo/k-switch/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-000000.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-000000.svg)](#download)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-000000.svg)](https://tauri.app/)

[Download](#download) · [Why K-Switch](#why-k-switch) · [pi](#pi-first-class) · [Quick start](#quick-start) · [How it works](#how-it-works) · [FAQ](#faq)

English | [简体中文](README_ZH.md)

</div>

> **Third-party fork.** K-Switch is a third-party, slimmed-down fork of [CC Switch](https://github.com/farion1231/cc-switch), built to address parts of upstream that had become bloated. It is not the official CC Switch and is not affiliated with its maintainers. Upstream is MIT-licensed; K-Switch keeps the license and attribution.

## Only the switch

K-Switch does one job: it points your coding tool at the provider you choose by writing the configuration file that tool already reads.

The normal path is direct. No local gateway has to sit between your agent and the provider. K-Switch is organized around providers and config files, not around a gateway dashboard or an all-in-one agent platform.

Your local files are the source of truth. K-Switch writes them directly and does not create a per-provider sidecar file, a second config tree, or a shadow copy that drifts from the real one. The app's own database stores K-Switch state; the files your tools read remain authoritative.

<p align="center">
  <img src="assets/screenshots/main.png" alt="K-Switch provider list" width="900" />
</p>

<p align="center"><sub>The provider list. Screenshot uses placeholder providers; no real endpoints or keys are shown.</sub></p>

## pi, first class

pi gets the deepest surface in K-Switch. Other tabs manage a provider list; this one manages the file pi actually reads: `~/.pi/agent/models.json`.

- **Disk is the only truth.** Providers and models are read and written in place; no pi data is copied into the K-Switch database. Edits from pi, from another tool or by hand stay authoritative, and a file watcher refreshes the page when the file changes.
- **Faithful writes.** Provider order, model order and unknown fields survive a save. Writes are atomic, and a malformed file opens a repair view with the line and column instead of being overwritten.
- **Full model editing.** Per-model context window, max output, image input, reasoning, thinking-level mapping, display name and extra JSON. Fetch the model list from the provider, or test one model before saving.
- **Model profiles.** A curated default table prefills context window, output limit and thinking levels from the model ID, with a built-in copy and an optional daily update check.
- **Header templates.** Reusable non-credential header sets live in K-Switch's data directory and can be applied to any pi provider in one click.
- **pi prompts.** Edit `AGENTS.md`, `SYSTEM.md` and `APPEND_SYSTEM.md` in place.
- **Compatibility controls.** Explicit switches for developer role, streaming usage, reasoning effort, `store`, `finish_reason` and the max-token field name, plus extra JSON for anything the form does not cover.

K-Switch never reads pi's `auth.json` and never writes pi's `settings.json`; renaming a provider that pi uses as `defaultProvider` only raises a warning.

This work is scoped to pi: the interaction flows of Gemini CLI, OpenCode, OpenClaw, Hermes and Claude Desktop are unchanged.

## Why K-Switch

- **Native config, no sidecar.** K-Switch edits the file each tool already reads. There is no `k-switch/providers/*.json` tree to keep in sync.
- **One-click switching.** Pick a provider in the window or from the tray. The native config changes; your work does not.
- **Layered configuration.** Provider routing, reusable common-config profiles and the effective config are kept separate, composed in order, and written transactionally.
- **Atomic Codex switching.** `auth.json` and `config.toml` are updated together, with rollback when a write fails.
- **Protected migration.** Import an official CC Switch instance once, explicitly, with no continuous sync back into it.
- **Coexists with CC Switch.** Separate app identity and private data; both tools still edit the same native harness config.
- **Cross-platform.** Windows, macOS and Linux, with the same data-directory behavior for installed and portable builds.

## Supported tools

| Tool | What K-Switch manages |
| --- | --- |
| **pi** | First-class surface: direct `~/.pi/agent/models.json` read/write, model profiles, header templates and prompt files |
| **Claude Code** | Provider routing, model roles and native settings |
| **Codex** | `auth.json` + `config.toml`, atomic switching and menu mappings |
| **Gemini CLI** | Provider and model configuration |
| **OpenCode** | Provider configuration |
| **OpenClaw** | Provider configuration |
| **Hermes** | Provider configuration |
| **Claude Desktop** | Third-party provider profiles |

Each tool keeps its own config location. K-Switch does not move those files into its data directory.

## Download

Get the latest build from **[GitHub Releases](https://github.com/Sakyvo/k-switch/releases)**.

| Platform | Packages |
| --- | --- |
| **Windows** | `.msi` installer or portable `.zip` |
| **macOS** | `.dmg` or `.zip` |
| **Linux x86_64** | `.AppImage`, `.deb` or `.rpm` |
| **Linux arm64** | `.AppImage`, `.deb` or `.rpm` |

If a macOS build is unsigned, open it from Finder by holding **Control** while clicking the app, choose **Open**, then confirm **Open**. This step is only needed for unsigned builds.

Release assets are produced by the repository's release workflow. If an asset for your platform is missing, build from source with the steps below.

## Quick start

1. **Install** the build for your platform from Releases.
2. **Add a provider.** Pick a preset or choose Custom, then enter the endpoint and API key.
3. **Switch.** Select the provider. K-Switch writes the native config file; restart the tool only if it caches configuration at launch.
4. **Optional: use a common-config profile.** Keep model and behavior settings in one reusable profile and apply it when you want it to become the native config.

Already using the official CC Switch? Run the protected one-time migration from K-Switch, review what was found, and keep both apps separate afterward.

## How it works

```text
K-Switch provider card
        │
        │ writes the native file
        ▼
~/.claude/settings.json · ~/.codex/config.toml · ~/.pi/agent/models.json · …
        │
        │ read at runtime
        ▼
Claude Code · Codex · Gemini CLI · OpenCode · OpenClaw · Hermes · pi
```

- The file is the contract. K-Switch does not ask the agent to talk to a new local API just to switch providers.
- Writes are explicit. Switching, saving and applying a profile are the moments K-Switch touches the native config.
- External edits are respected. If you change a native file by hand, that file remains the source of truth.
- Common-config profiles are K-Switch-managed templates. They become part of the native config only when you apply them.

## Also included

These upstream-native capabilities are kept for people who need them. None of them are required for a basic switch:

- **MCP servers** — discover from disk, inspect, and distribute explicitly to other tools.
- **Skills** — discover from disk, inspect, and distribute explicitly to other tools.
- **Global prompts** — edit the prompt files the tools already read, with disk changes taking precedence over editor drafts.
- **Sessions** — browse local session history and copy a resume command.
- **Optional local proxy** — takeover and failover when you deliberately want a local route. It stays off the normal switching path.

## FAQ

**Is K-Switch a gateway?**

No. Switching is a direct config write. An optional local proxy exists for takeover and failover, but it is not required and it is not the product's center.

**Does K-Switch create its own provider config files?**

No per-provider sidecar files and no second config tree. It writes the native files your tools read. K-Switch's own database holds app state, not a replacement config for your tools.

**Can I use K-Switch alongside CC Switch?**

Yes. The two apps have separate identities and private data, and both edit the same native harness config. If both write the same file, the last write wins.

**Where does K-Switch store its data?**

By default, in a `data/` directory next to the program (next to the `.app` on macOS). If that location is not writable, K-Switch falls back to `~/.k-switch`. Native tool configs stay in their own locations.

## Development

```bash
pnpm install
pnpm dev       # Tauri dev mode
pnpm build     # build
```

All generated output lives under `.target/`.

## License

MIT. K-Switch retains the upstream CC Switch attribution. See [LICENSE](LICENSE).

credits: [linux.do](https://linux.do) community
