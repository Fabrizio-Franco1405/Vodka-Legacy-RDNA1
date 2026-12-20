# Vodka-Legacy-RDNA1

Independent community fork focused on **AMD RDNA1 (RX 5600 XT / 5700 / 5700 XT)** and **Linux/Proton** compatibility, tooling, and performance engineering.

> **Independent versioning:** Releases in this repository (starting at **v0.1.0**) are versioned independently from upstream Vodka and LARP. See [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) for upstream credits and licenses.

## Downloads

Get the latest Linux/Proton release package from the [Releases page](https://github.com/Fabrizio-Franco1405/Vodka-Legacy-RDNA1/releases).

## Key Features

- **Native Linux Launcher (Rust / egui):** Manage paths, console profile (`series-s` / `series-x`), resolution, shader preparation, saves, and runtime logs directly on Linux via Steam Proton.
- **Complete Localization (I18N):** Synchronized multi-language UI with fallback verification tests.
- **Silent `settings.ini` Bi-Directional Sync:** Keeps in-game `F10` settings and launcher overrides synchronized automatically without cluttering the interface.
- **RDNA1 / Linux Defaults:** Enables `LARP_PACK_COPIES=1`, native `d3dcompiler_47` override for ambient lighting fallback, Discord Rich Presence toggle, and playtime tracking.
- **Preserved Memory Stability:** Keeps upstream memory/residency management (`cardmem` / `pager`) intact for zero OOM/TDR regressions.

## Quick Start (Linux + Proton)

1. Download and extract `Vodka-Linux-Proton-<version>-linux-x86_64.zip`.
2. Run `./vodka-linux-launcher`.
3. Select your Vodka directory (`vodka.exe`), game directory (`game_scarlett_master.exe`), and Proton binary (e.g. `Proton - Experimental`).
4. Click **Prepare Shaders** on first run, then **Play**.

## Build and Test Locally

```bash
./scripts/linux/linux-test.sh
./scripts/linux/build-linux-release.sh v0.1.0
```

## Branches

- `main` — default active branch for releases and development.
- `vodka-patch` — preserved historical reference branch.
