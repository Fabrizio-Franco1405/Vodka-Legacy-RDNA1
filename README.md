# Vodka Legacy

**Independent versioning:** Vodka Legacy (formerly Vodka NoMesh / `larp-nomesh-patch`) is an independent community-maintained compatibility fork of [upstream Vodka](https://github.com/skuza-oss/vodka) and LARP. Our release numbers, such as **v0.8.8**, are assigned independently and have no numerical correspondence to upstream Vodka release numbers. For example, Vodka Legacy v0.8.8 uses upstream Vodka v0.7.6; it is not upstream Vodka v0.8.8. Upstream version numbers may advance separately.

[**v0.8.8 preview (Windows x64)**](https://github.com/cgz12345/vodka-legacy/releases/tag/v0.8.8) · [Direct ZIP download](https://github.com/cgz12345/vodka-legacy/releases/download/v0.8.8/vodka-nomesh-v0.8.8-win64.zip) · [v0.8.7 rollback](https://github.com/cgz12345/vodka-legacy/releases/tag/v0.8.7) · [v0.8.5 rollback](https://github.com/cgz12345/vodka-legacy/releases/tag/v0.8.5)

Vodka Legacy translates mesh shader work into compute and raster passes for Direct3D 12 GPUs without native mesh shaders. It also includes compatibility paths for missing barycentrics and ray tracing.

| Choose | When to use it | Executable |
| --- | --- | --- |
| **Vodka Legacy v0.8.8** · preview | Vodka 0.7.6 with compatibility, stability and launcher fixes; automated checks passed, physical GPU coverage remains limited. | `vodka.exe` |
| **Vodka Legacy v0.8.5** · prior release | Vodka 0.7.0 runtime, Radeon lighting changes and Mesh batch optimizations. Keep v0.8.4 available for rollback. | `vodka.exe` |
| [Earlier LARP-based NoMesh v0.7.0](https://github.com/cgz12345/vodka-legacy/tree/daec7e03cd4b195de42c8365c831c629dd5b1583) | Use the earlier LARP-based NoMesh release if it runs better on your system or you need a comparison. | `larp.exe` |

> **Our earlier LARP-based v0.7.1 release was withdrawn** after reports of crashes and rendering regressions. I released it without enough gameplay testing, and I’m sorry for the time you spent troubleshooting. Please keep your saves and shader cache when changing versions.

## Development branches

- [`vodka-patch`](https://github.com/cgz12345/vodka-legacy/tree/vodka-patch) — public/default branch.
- [`vodka-dev`](https://github.com/cgz12345/vodka-legacy/tree/vodka-dev) — **the only active Vodka development branch**, used for future upstream integrations and all new fixes.
- [`larp-patch`](https://github.com/cgz12345/vodka-legacy/tree/larp-patch) — preserved final LARP-based source.

[Archived branches and exact commit history](https://github.com/cgz12345/vodka-legacy/blob/vodka-dev/docs/branch-archive-20261216.md). Use version tags for reproducible builds.

## v0.8.8 — current release status

- Upstream Vodka **0.7.6**, source commit [`2739c1f`](https://github.com/cgz12345/vodka-legacy/commit/2739c1f96376c682aea6814d178b7a285cce7163).
- Windows build, automated regressions (including D3D12 WARP), replay integrity and packaged runtime validation passed. See [CI run](https://github.com/cgz12345/vodka-legacy/actions/runs/49813440001).
- Includes legacy buffer-copy state tracking and indexed-view batch binding corrections, plus the inherited compatibility and launcher fixes.
- A community RX 5700 XT run of this exact source lasted 26 minutes with a warmed cache, without an obvious severe sustained slowdown; indoor overexposure and long thin-list waits remain ([#101](https://github.com/cgz12345/vodka-legacy/issues/101)). This is not long-session or all-GPU validation.
- Keep a previously working build available; the new release is a preview, not a guarantee that all affected cards or scenes are fixed.

**For players:** thank you for the existing feedback. There is no need to repeat benchmarks, reproduce crashes, compile code, change experimental flags or collect additional logs for us. If a problem occurs during normal gameplay, sharing what you already have is entirely optional. We will prioritize code fixes and automated regression coverage.

## Historical community-tested status — v0.8.5

Community-tested v0.8.5 is playable on several Pascal and RDNA1 systems, but compatibility and performance are not uniform. Keep a working older build as a fallback. The following status reflects community testing, not a claim that every GPU has been fixed.

### Confirmed progress

- **RDNA1 outdoor lighting:** close-range direct sunlight and shadows were restored in the tested RX 5700 XT scenes ([#91](https://github.com/cgz12345/vodka-legacy/issues/91#issuecomment-7672072803)); an RX 5600 XT user also reports improved lighting ([#76](https://github.com/cgz12345/vodka-legacy/issues/76)). This is substantial progress, not confirmation that every AMD lighting defect is gone.
- **Pascal:** GTX 1070 users report improved FPS and input latency in v0.8.5, although stutter, flickering and crashes remain ([#18](https://github.com/cgz12345/vodka-legacy/issues/18), [#79](https://github.com/cgz12345/vodka-legacy/issues/79)).
- **Map and phone rendering:** the purple map triangle/topology regression was fixed in v0.8.4 ([#77](https://github.com/cgz12345/vodka-legacy/pull/77)). A GTX 1080 Ti tester reports working phone, map and indoor lighting in v0.8.4 ([#103](https://github.com/cgz12345/vodka-legacy/issues/103)); remaining phone defects should be reported as specific rendering artifacts, not automatically attributed to the original black-screen issue.
- **Low-VRAM allocation:** v0.8.4 introduced the capacity-based Shadow Slabs default after a GTX 1060 6 GB report ([#85](https://github.com/cgz12345/vodka-legacy/issues/85)). v0.8.5 adds further memory-budget management and telemetry; long-session behavior still needs work.

### Remaining known problems

| Priority | Problem | Evidence / status |
| --- | --- | --- |
| **P0** | GPU hangs, device removal and long-session crashes (especially GTX 10-series) | GTX 1070 v0.8.5 logs show repeated `0x887A0006` hangs, unfinished submissions and queue waits, even with reported dedicated-memory usage below budget. A later watchdog/CPU exception also follows a prolonged GPU wait. Investigate command validity, fence ordering and resource lifetime rather than assuming an out-of-memory crash. [#18](https://github.com/cgz12345/vodka-legacy/issues/18), [#92](https://github.com/cgz12345/vodka-legacy/issues/92). |
| **P0** | RDNA1 progressive FPS degradation, stutter and memory pressure | A 59-minute RX 5700 XT v0.8.5 session shows rising GPU waits, VRAM above its DXGI budget and near-exhausted system commit. The root cause (residency, resource retirement, system commit, or other overhead) is not yet established. [#101](https://github.com/cgz12345/vodka-legacy/issues/101). |
| **P1** | Intermittent geometry/texture flicker and disappearing objects | GTX 1070 reports flicker with native rendering and with upscalers; RX 5700 XT reports intermittent missing sections of a yacht model. Mesh/indirect execution, aliasing and synchronization need investigation. [#18](https://github.com/cgz12345/vodka-legacy/issues/18). |
| **P1** | Remaining lighting, shadows and reflections | RDNA1 sunlight is substantially improved, but indoor speckled/over-bright surfaces, camera-dependent artifacts and shadow-edge defects still need work. Some artifacts occur at native resolution with FG and SR disabled. [#91](https://github.com/cgz12345/vodka-legacy/issues/91), [#98](https://github.com/cgz12345/vodka-legacy/issues/98), [#73](https://github.com/cgz12345/vodka-legacy/issues/73). |
| **P1** | Late texture/geometry streaming, cutscene loading and intermittent missing assets | GTX 1070 and GTX 1060 reports persist, even when some other visual or memory issues have improved. [#79](https://github.com/cgz12345/vodka-legacy/issues/79), [#85](https://github.com/cgz12345/vodka-legacy/issues/85). |
| **P1** | Support for older AMD Polaris and Vega GPUs | RX 570 reaches rendering but reports shadow-copy desynchronization/device hangs; Vega 64 has loading-stage hangs. Stable gameplay is not confirmed. RX 470/480/570/580/590, Vega 56/64 and Radeon VII compatibility patches are especially welcome. [#97](https://github.com/cgz12345/vodka-legacy/issues/97), [#95](https://github.com/cgz12345/vodka-legacy/issues/95). |
| **P2** | Shader compilation, F10/input, and third-party launcher integration | Some startup failures are build/launcher-specific (e.g. obsolete `--lang` argument in Launcher VI for v0.8.4); input-lock fixes need hardware confirmation. [#58](https://github.com/cgz12345/vodka-legacy/issues/58), [#96](https://github.com/cgz12345/vodka-legacy/issues/96), [#104](https://github.com/cgz12345/vodka-legacy/issues/104). |

**AMD players:** keep the default shader compatibility settings. The earlier test relaxing `LARP_NO_LIVE_QUADS` caused immediate device removal on an RX 5700 and was withdrawn. Please do not use the NVIDIA-only workaround below on AMD.

Material-specific defects may originate in upstream Vodka/LARP or the title; reports and code contributions that isolate the responsible pass are particularly helpful.

### Historical GTX 1060 workaround — v0.8.4 only

Thanks to [@realmalikov](https://github.com/realmalikov), who confirmed that this setting fixed the overblown reflections, indoor glare and pixelated phone screen on a **GTX 1060 6 GB** (with remaining phone brightness/visibility issues in some locations) in [#78](https://github.com/cgz12345/vodka-legacy/issues/78#issuecomment-7666647988).

**NVIDIA Pascal only; confirmed on GTX 1060. Do NOT use this on AMD.** An RX 5700 crashed with device removal when using the same setting ([#73 test result](https://github.com/cgz12345/vodka-legacy/issues/73#issuecomment-7666544782)). Other NVIDIA models are not yet verified.

If you are still using v0.8.4 on a GTX 1060 and encounter these specific visual issues, close the game and launcher, open PowerShell in the extracted v0.8.4 folder, and run:

```powershell
$env:LARP_NO_LIVE_QUADS='35dff73759428365,43fc2af1f70920f1,59b1ba494f18c894,b37565055f2f7d3b,c10e7d95d8266d2a'
.\vodka-launcher.exe
```

This historical, temporary session-only workaround is not a recommendation for v0.8.8; keep the current release defaults. To undo it, close the game, launcher and PowerShell, then launch normally. AMD users should keep the original compatibility defaults.

## Using v0.8.8

Use the complete Windows package from the [release page](https://github.com/cgz12345/vodka-legacy/releases/tag/v0.8.8). Keep default GPU compatibility flags and a backup of your working release. Switching versions or performing further tests is entirely optional.

## ❤️ Contributors wanted — help us fix the hard problems

**Let's make older GPUs playable together!** I currently only have a Tesla V100 16 GB for local GPU testing. Community testing and focused code contributions on AMD and older NVIDIA hardware are especially valuable. Small PRs are welcome, including AI-assisted work, with honest test results.

[**Find an issue to work on**](https://github.com/cgz12345/vodka-legacy/issues) · [**Fork this project**](https://github.com/cgz12345/vodka-legacy/fork) · [**Open a pull request**](https://github.com/cgz12345/vodka-legacy/compare) · [Build from source](#build-from-source)

### Code we need most

| Priority | Code area | What a useful PR could do |
| --- | --- | --- |
| **P0** | D3D12 GPU execution and synchronization | Fix fence dependencies between graphics, compute and copy queues; audit submission retirement, retained resources, UAV/alias/legacy barriers, and waits that proceed before their prerequisites are satisfied. Add regression tests for the demonstrated failure, not just blanket synchronization. |
| **P0** | Long-session memory and residency | Investigate pool reclamation, alias lifetimes, texture paging, descriptor retirement, process commit growth and VRAM budget enforcement. Add telemetry that separates live allocations, reusable slack and pending retirement. Compare the same scene after prolonged traversal and after restarting. |
| **P1** | Mesh emulation / ExecuteIndirect | Validate GPU-generated arguments, count buffers, offsets, scratch-buffer ownership and transitions. Diagnose dropped indirect draws and intermittent missing geometry. A safe fix must preserve geometry, ordering and performance. |
| **P1** | AMD RDNA1 shader translation / rendering | Reproduce indoor temporal speckling and remaining shadow/reflection defects; isolate shader hashes/passes, quad/derivative correctness and temporal history behavior at native resolution. Preserve the v0.8.5 sunlight recovery and existing AMD stability workarounds. |
| **P1** | Texture streaming and descriptor compatibility | Investigate delayed geometry/texture availability, cutscene population, mapping invalid descriptors to null, and descriptor capacity/reuse. Avoid reducing streaming budgets blindly: smaller pools can worsen missing assets. |
| **P1** | Polaris, Vega and older NVIDIA compatibility | Bring up RX 470/480/570/580/590, Vega 56/64 and Radeon VII where feasible. Investigate GPU capabilities, shader wave behavior, legacy barriers, no-ray-tracing/barycentrics paths and driver-specific failures. Include GPU/driver and logs even if the card never enters the world. |
| **P2** | Performance, SR/FG and frame pacing | Profile base FPS, 1% lows, command preparation, pipeline compilation and GPU execution; improve translation and batching without reducing correctness. Investigate XeSS/FSR history, motion vectors, ghosting and stutter only after isolating native rendering. |
| **P2** | Infrastructure and diagnostics | Improve crash diagnostics/DRED, shader and pipeline regression tests, build/launcher compatibility and reproducible benchmarks. Documentation and minimal test harnesses are welcome. |

For the AMD lighting investigation, see [the development notes](https://github.com/cgz12345/vodka-legacy/blob/1703b3d6516ceacc793d3af623a09aa6e996d04f/docs/rdna1-lighting-followup.md). The work is no longer limited to missing sunlight: stability, long-session performance and flickering/missing geometry now deserve at least as much attention.

### Your first PR

1. Fork the repository and branch from [`vodka-dev`](https://github.com/cgz12345/vodka-legacy/tree/vodka-dev). Target that branch for new PRs.
2. Pick an issue and keep the change focused. For Vodka, submit reproducible patches in `vodka-port/` and integration tooling, not the generated source tree. Clearly distinguish upstream fixes from NoMesh-specific changes.
3. Link the issue, explain the root-cause evidence and code change, and include GPU/driver, exact build, reproduction steps and available before/after results. For performance changes, use the same scene/settings with frame generation off and a warmed cache; report base FPS and frame times. Report compile-only or untested work honestly.

Existing player reports are greatly appreciated. No additional experiments, logs or repeated tests are expected; contributions are entirely optional.

See [AGENTS.md](AGENTS.md) and the [build instructions](#build-from-source). Submit source changes only, not game binaries, assets or compiled shader caches. Accepted work will be credited to its authors. AI-assisted PRs are welcome, but avoid unverified claims, broad experimental changes and unnecessary performance regressions.

## First launch

Extract the whole ZIP into a new writable folder. Keep the DLLs and shader folders together. Use the same launcher and cache for preparation and play.

### Recommended settings

On my **Tesla V100 16 GB**, I use **1664×936**, **XeSS Balanced** for upscaling and **XeSS frame generation 2×**. Selecting 1680×1050 fell back to 1664×936 on my system. Start with automatic memory budgets. Restart after changing resolution or frame generation. If performance is poor, try 1280×720 with frame generation off to check base FPS.

### Recommended — prepare shaders before playing

1. Open `vodka-launcher.exe` and select your game folder.
2. In **Settings → Advanced**, search for **Lazy Pipeline Compilation** and leave it **off**.
3. Click **Prepare Shaders** and wait for it to finish. Then click **Play**. Let the initial pipeline loading finish too.
4. Keep the cache between runs. Some effects can still stutter the first time you see them.

### Start sooner — skip the separate preparation step

In **Settings → Advanced**, enable **Lazy Pipeline Compilation**, then click **Play** directly. Skip **Prepare Shaders**. The game still prepares compute and previously used graphics pipelines while loading. New graphics pipelines compile as needed, so entering a new area can briefly reduce FPS. To return to full preloading, turn the option off and follow the recommended steps above.

### PowerShell alternative

Open PowerShell in the extracted folder. Choose **one** of the following methods. Replace the example path with the folder containing `game_scarlett_master.exe`.

**Prepare first, then play** (recommended)

```powershell
$game = 'D:\Games\YourGame'
$env:LARP_CACHE_DIR = Join-Path $PWD 'cache'
$env:LARP_SHADER_REPLACE = Join-Path $PWD 'shader-replace'
.\vodka.exe prepare-shaders "$game"
if ($LASTEXITCODE -eq 0) {
    .\Play-LARP-NoMesh.cmd -GameExe "$game\game_scarlett_master.exe"
}
```

If memory is tight, add `--jobs 4` to the preparation command. The launcher normally skips the optional `--pipelines` driver check. Leave that flag out for ordinary play.

**Start directly and allow menu input during warmup** (optional)

```powershell
$game = 'D:\Games\YourGame'
$env:LARP_LAZY_PIPELINES = '1'
$env:LARP_NO_HOLD = '1'
.\Play-LARP-NoMesh.cmd -GameExe "$game\game_scarlett_master.exe"
```

`LARP_LAZY_PIPELINES` defers unseen graphics pipelines. `LARP_NO_HOLD` releases the startup menu input hold. Neither removes all loading or compilation stalls. Close this PowerShell window after playing to discard these session settings.

## Hardware notes

To verify XeSS 2×, compare presents per second with pictures shown in the log during steady gameplay.

| GPU | Evidence and limits |
| --- | --- |
| NVIDIA Volta | Local V100 gameplay confirmed XeSS 2× output. |
| NVIDIA Pascal | GTX 10-series users report successful gameplay and improved performance, but intermittent flicker, stutter and GPU hangs persist in v0.8.5. [#18](https://github.com/cgz12345/vodka-legacy/issues/18) · [#48](https://github.com/cgz12345/vodka-legacy/issues/48) |
| AMD RDNA 1 | RX 5600 XT / 5700 XT users report improved lighting in v0.8.5; remaining visual artifacts, long-session FPS degradation and stability are under investigation. [#73](https://github.com/cgz12345/vodka-legacy/issues/73) · [#91](https://github.com/cgz12345/vodka-legacy/issues/91) |

XeSS frame generation depends on the GPU and driver. Intel recommends Radeon RX 6000 or newer for AMD systems. [Intel XeSS hardware guidance](https://www.intel.com/content/www/us/en/developer/topic-technology/gamedev/xess.html)

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Slow first launch | Let shader and pipeline preparation finish. Compare the same scene after restarting with the same cache. |
| Low FPS or input lag | Turn frame generation off, check native FPS, then try 1280×720. Leave memory budgets on automatic for the first run. |
| Missing geometry, flicker or crashes | Record the scene, GPU, VRAM, driver, build and settings. Include a screenshot and the latest log from `logs/` when using the command launcher. |

For contributors investigating a D3D12 crash, run `Play-LARP-NoMesh.cmd -DebugDred` from a terminal in the extracted folder. The debug layer requires Windows Graphics Tools. Review logs for personal paths before attaching them to an [issue](https://github.com/cgz12345/vodka-legacy/issues).

> **Security:** Do not run untrusted PowerShell scripts posted in issues. The v0.8.4 topology fix for the purple map triangle was verified by its contributor; report any recurrence with the exact build.

This community project uses AI-assisted development and testing. We appreciate voluntary hardware reports and code contributions; ordinary players need not perform additional testing.

## Historical LARP and Vodka relationship

The archived LARP and Vodka histories share [fd650bb](https://github.com/cgz12345/vodka-legacy/commit/fd650bb970f16ac4f08de8f9e99a187ee6c4d6b9). Vodka builds from a pinned [upstream Vodka](https://github.com/skuza-oss/vodka) checkout plus this repository’s migration patches. The `larp/` directory supplies inputs to that process. Compare the generated `vodka-integration/` tree with LARP before porting a change.

| Area | Vodka implementation |
| --- | --- |
| Already present | XeSS SR and FG, the FFX include path from [#43](https://github.com/cgz12345/vodka-legacy/pull/43), device-removal fence handling, mono audio fallback, adaptive streaming budgets and in-world pipeline worker limits. |
| Texture memory | Vodka compacts sparse heaps by moving live textures and dropping cached ones. LARP has a separate optional heap eviction policy (`LARP_KEPT_BY_HEAP`). |
| XeSS history | Vodka checks the input epoch, dimensions and flags. LARP also compares successive camera views and explicitly pauses FG on bypassed presents. |
| Experimental features | LARP’s `LARP_FOCUS_MASK_CLEAR` switch has no corresponding Vodka implementation in this snapshot. |

This comparison covers [Vodka 89c42a0](https://github.com/cgz12345/vodka-legacy/tree/89c42a0f62caa8344e1198f1013e0280325234fe) and [LARP 5c6e555](https://github.com/cgz12345/vodka-legacy/tree/5c6e555727f5498162c2dcab062aa4115c869f1c). The preserved LARP branch includes development work beyond the v0.7.0 download.

### Build from source

**Reproduce v0.8.8:** check out [the exact release tag](https://github.com/cgz12345/vodka-legacy/tree/v0.8.8) in a clean clone. Follow the [pinned Windows integration workflow](https://github.com/cgz12345/vodka-legacy/blob/v0.8.8/.github/workflows/vodka-075-sync.yml) for toolchain, SDK, tests, build and runtime packaging. Despite the historical workflow filename, this release integrates Vodka 0.7.6.

From that clean checkout (Git, Python 3 and PowerShell):

```powershell
git config core.autocrlf false
git config core.longpaths true
git init vodka-base
git -C vodka-base config core.autocrlf false
git -C vodka-base fetch --no-tags https://github.com/skuza-oss/vodka.git 926b76cb0a931daeb6f8bf04cd99907f4ff2f1cf:refs/heads/vodka075
git -C vodka-base fetch --no-tags https://github.com/skuza-oss/vodka.git 0f331e0875b1fec4acfb663a098a4d4bd7bc0fdc:refs/heads/vodka076
python tools/prepare-vodka075.py --vodka vodka-base --out vodka-candidate --ledger candidate076.json
python tools/verify-vodka071-source.py --source vodka-candidate --ledger candidate076.json --expected-tree afb2758358de1e55bb12284484bfd3d0a811c8c9
```

Use a new output directory. Build from `vodka-candidate` following the remaining workflow steps. Deploy the matching shader replacements and runtimes together; do not mix files from different releases. For new development, use [`vodka-dev`](https://github.com/cgz12345/vodka-legacy/tree/vodka-dev) and its current integration workflow rather than assuming the release tree stays current.

[Community contribution history](https://github.com/cgz12345/vodka-legacy/blob/daec7e03cd4b195de42c8365c831c629dd5b1583/docs/contributions.md) · [Third-party notices](THIRD-PARTY-NOTICES.md) · [Earlier tuning guide](https://github.com/cgz12345/vodka-legacy/blob/89c42a0f62caa8344e1198f1013e0280325234fe/README.md)

## License & Credits

GPL-3.0-or-later (matching upstream LARP / Darner).

### Notable community contributors

This list recognizes substantial code contributions, technical investigations, reproducible diagnostics and real-hardware testing. Inclusion does not imply that an open issue is fixed or that a contributor is an upstream maintainer.

- **[@itszzshotz](https://github.com/itszzshotz)**: GTX/Pascal compatibility patches, shader optimizer and hot-path ideas, same-GPU gameplay comparisons, and the FidelityFX frame-interpolation include-path fix ([PR #43](https://github.com/cgz12345/vodka-legacy/pull/43)) ([integration notes](docs/contributor-gtx-audit.md), [#25](https://github.com/cgz12345/vodka-legacy/issues/25)).
- **[@LRigsLana](https://github.com/LRigsLana)**: verified map topology and indoor ambient fixes ([#77](https://github.com/cgz12345/vodka-legacy/pull/77), [#74](https://github.com/cgz12345/vodka-legacy/pull/74)).
- **[@lucabae](https://github.com/lucabae)**: RX 580/Polaris PSO capability investigation, real-hardware validation, and the original rasterizer, blend, sampler and depth-bounds compatibility fix ([PR #144](https://github.com/cgz12345/vodka-legacy/pull/144), [#141](https://github.com/cgz12345/vodka-legacy/issues/141)); the fix was adapted for the 0.8.7 candidate's generated source and cache handling.
- **[@joacoaurinegro17-lgtm](https://github.com/joacoaurinegro17-lgtm)**: controlled low-VRAM measurements ([#85](https://github.com/cgz12345/vodka-legacy/issues/85)).
- **[@KotTyzik](https://github.com/KotTyzik)**: RX 5700 compatibility testing and device-removal log ([#73](https://github.com/cgz12345/vodka-legacy/issues/73#issuecomment-7666544782)).
- **[@realmalikov](https://github.com/realmalikov)**: GTX 1060 lighting and phone-screen workaround verification ([#78](https://github.com/cgz12345/vodka-legacy/issues/78#issuecomment-7666647988)).
- **[@1titcharito-ops](https://github.com/1titcharito-ops)**: controlled RX 5600 XT performance/VRAM comparisons, v0.8.4 fix verification and the detailed five-test v0.8.5 native/FG benchmark, descriptor-capacity and AliasPool findings ([#6](https://github.com/cgz12345/vodka-legacy/issues/6#issuecomment-7666682420)).
- **[@rafabots](https://github.com/rafabots)**: log parser correction and regression tests for session-watch samples ([PR #126](https://github.com/cgz12345/vodka-legacy/pull/126)), plus submission-retirement and fence diagnostic review ([#105](https://github.com/cgz12345/vodka-legacy/issues/105)).
- **[@azazellovip](https://github.com/azazellovip)**: RX 5700 XT long-session performance and residency investigation, including recovery after GPU device restart ([#101](https://github.com/cgz12345/vodka-legacy/issues/101)); instrumented RDNA1 reflection-path and shader/resource analysis ([#128](https://github.com/cgz12345/vodka-legacy/issues/128)).
- **[@SumsiRI](https://github.com/SumsiRI)**: controlled GTX 1070 mobile performance/crash comparisons, detailed device-removal and submission-retirement evidence, and identification of a hazardous async-compute-off configuration ([#92](https://github.com/cgz12345/vodka-legacy/issues/92), [#105](https://github.com/cgz12345/vodka-legacy/issues/105)).
- **[@dimrzds](https://github.com/dimrzds)**: reproducible RDNA1 quad-mask shader-variant warnings across 19 runs, cross-version comparison and output-signature analysis ([#78](https://github.com/cgz12345/vodka-legacy/issues/78)).
- **[@kamnevsergeu-eng](https://github.com/kamnevsergeu-eng)**: 4h 17m RX 5700 XT stability and frame-pacing report ([#124](https://github.com/cgz12345/vodka-legacy/issues/124)).
- **[@xhzhhh985](https://github.com/xhzhhh985)**: long-session GTX 1660 Ti streaming, phone UI and reflection report with stall measurements ([#125](https://github.com/cgz12345/vodka-legacy/issues/125)).

### Upstream and external project credits

- **[@hodenbaer](https://github.com/hodenbaer)**: upstream Vodka [PR #1531](https://github.com/skuza-oss/vodka/pull/1531), scoped indirect lighting-dispatch guard and signature diagnostics, backported to the full 0.7.1 integration.
- **Upstream**: [Vodka](https://github.com/skuza-oss/vodka), [LARP](https://git.gtahub.st/gamingwithhomie69/larp) / Darner contributors.
- **Windows AMD pixel-shader fixes (`LARP_HEAP_FIRST_LANE`, `LARP_NO_LIVE_QUADS`)**: ported from upstream `v1.3.0-amd-rc.2` (with RX 5600 XT root-cause isolation by `@1titcharito-ops` in [#6](https://github.com/cgz12345/vodka-legacy/issues/6)).
- **Non-DXR-1.1 clean ray-query miss lowering (`LARP_RT_MISS`) & unbuilt-BVH indoor skip list**: credited to [`cicicitroen/pascal-gtx10`](https://github.com/cicicitroen/pascal-gtx10) (GPL-3.0-or-later).
