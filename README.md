# Powerflow Liquid

> A local macOS power analysis dashboard based on the original [Powerflow](https://github.com/lzt1008/powerflow) project.

[![Platform](https://img.shields.io/badge/platform-macOS-lightgrey)](#requirements)
[![Tauri](https://img.shields.io/badge/Tauri-2.11.x-blue)](#tauri-version-alignment)
[![Vue](https://img.shields.io/badge/Vue-3-42b883)](#status)
[![Rust](https://img.shields.io/badge/Rust-backend-orange)](#status)
[![License](https://img.shields.io/badge/license-MIT-green)](#license)

Powerflow Liquid is a Mac-only power and battery monitoring app built with Tauri, Vue, and Rust. It focuses on local Mac power analysis: battery flow, screen power, SoC/system estimates, battery health, power history, and high-energy process ranking.

This project is maintained and redesigned by [sellength](https://github.com/sellength). It is based on the original open-source Powerflow project by [lzt1008](https://github.com/lzt1008).

## Status

| Item | Value |
| --- | --- |
| Current version | `1.0.2` |
| Platform | macOS |
| App framework | Tauri 2.11.x |
| Frontend | Vue 3 + TypeScript + Vite |
| Backend | Rust |
| Package manager | pnpm |

## Highlights

- Mac-only dashboard for local power and battery analysis.
- Energy Status cards for screen, SoC, system, and current discharge/charge state.
- Power Flow visualization for battery, charging, and charged modes.
- Battery Health panel aligned with macOS system battery diagnostics where available.
- Current discharge/charge session tracking with battery percentage history.
- History chart with selectable overlays for screen, SoC, and system power.
- Top Energy Consumers panel using an estimated process energy score.
- Light/dark mode support with compact macOS utility styling.

## What This App Shows

| Module | Purpose |
| --- | --- |
| Energy Status | Fast overview of current screen, SoC, system, and battery session state. |
| Power Flow | Visualizes where power comes from and where it goes. |
| Battery Health | Shows maximum capacity, condition, cycle count, and temperature. |
| Top Energy Consumers | Ranks active processes by estimated energy impact. |
| History | Displays recent power trends and optional overlays. |

## Measurement Notes

Powerflow Liquid distinguishes between direct sensor values and calculated values.

- Screen power may be estimated depending on available macOS sensor data.
- SoC power may be estimated from available Apple Silicon/system readings.
- System power can be derived from battery output minus screen and SoC estimates.
- Battery health prioritizes macOS-reported maximum capacity and condition when available.
- Unavailable sensor values should not be displayed as fake `0 W`.

See [DEVELOPMENT.md](./DEVELOPMENT.md) for more detail about the data model, power semantics, and implementation notes.

## Requirements

- macOS
- Apple Silicon Mac recommended
- Rust stable
- pnpm
- Xcode Command Line Tools

## Development

Install dependencies:

```bash
pnpm install
```

Run the Tauri app in development mode:

```bash
pnpm tauri dev
```

Build the frontend:

```bash
pnpm build
```

Build the desktop app:

```bash
pnpm tauri build
```

Run backend tests:

```bash
cargo test -p tpower
```

Run a Rust check with a local clang module cache:

```bash
CLANG_MODULE_CACHE_PATH=$PWD/target/clang-module-cache cargo check
```

## Tauri Version Alignment

The frontend Tauri packages and Rust Tauri crates must stay on the same major/minor release family.

Current alignment:

```text
@tauri-apps/api          2.11.x
@tauri-apps/cli          2.11.x
tauri                    2.11.2
tauri-build              2.6.2
tauri-plugin-opener      2.5.4
tauri-plugin-fs          2.5.1
tauri-plugin-dialog      2.7.1
tauri-plugin-log         2.8.0
tauri-plugin-notification 2.3.3
tauri-plugin-positioner  2.3.2
tauri-plugin-shell       2.3.5
tauri-plugin-pinia       0.10.3
```

If development fails with `Found version mismatched Tauri packages`, check `package.json`, `pnpm-lock.yaml`, `src-tauri/Cargo.toml`, and `Cargo.lock` together.

## Project Structure

```text
crates/tpower/        Rust power/battery data normalization crate
src-tauri/            Tauri app backend, commands, tray, menus, local Mac data
src/components/power/ Powerflow Liquid dashboard components
src/composables/      Frontend power state and chart logic
locales/              English and Simplified Chinese text
```

## Documentation

- [CHANGELOG.md](./CHANGELOG.md): release history and major changes.
- [DEVELOPMENT.md](./DEVELOPMENT.md): technical architecture, data semantics, and maintenance notes.

## Attribution

Powerflow Liquid is an independent fork / derivative project based on the original Powerflow codebase.

- Original project: [Powerflow](https://github.com/lzt1008/powerflow)
- Original author: [lzt1008](https://github.com/lzt1008)
- Original repository: `https://github.com/lzt1008/powerflow`
- Original license: MIT

Current fork:

- Maintainer and redesign: [sellength](https://github.com/sellength)
- Current repository: `https://github.com/sellength/powerflow`

This fork keeps the original project attribution and MIT license notice. The current branch redesigns the dashboard, focuses the product scope on local macOS power analysis, and adds new data-model, UI, and build-readiness work on top of the upstream project.

## Relationship To Upstream

This repository is not the official upstream Powerflow release. It is a modified version maintained by `sellength`.

The original upstream repository is kept as the source reference:

```bash
git remote add upstream https://github.com/lzt1008/powerflow.git
```

When redistributing or modifying this fork, keep the original Powerflow attribution and MIT license intact.

## License

This project follows the original MIT license. See [LICENSE](./LICENSE).
