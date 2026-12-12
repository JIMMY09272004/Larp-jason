# Larp-jason

**English** | [繁體中文](README.zh-TW.md)

[![Latest Release](https://img.shields.io/github/v/release/JIMMY09272004/Larp-jason)](https://github.com/JIMMY09272004/Larp-jason/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/JIMMY09272004/Larp-jason/total)](https://github.com/JIMMY09272004/Larp-jason/releases)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**Larp-jason** is an unofficial Windows community fork of [LarpCity](https://github.com/larpcity/larp), focused on selectable AMD FSR and NVIDIA DLSS frame-generation pacing, compatibility and usability. Version 1.1 builds on LarpCity `v1.3.1-amd` stable, integrating AMD FidelityFX Swapchain pacing and a [VODKA](https://github.com/skuza-oss/vodka)-derived Streamline path, with thanks to [larp-amd](https://github.com/iceboerg00/larp-amd) for its AMD frame-generation and pacing work.

No game files, game code or assets are included. You must supply your own lawfully obtained game files. This independent community fork is not endorsed by the game developer, LarpCity, AMD or NVIDIA.

## Latest release: v1.1

[Full release notes](https://github.com/JIMMY09272004/Larp-jason/releases/tag/v1.1) · [All releases](https://github.com/JIMMY09272004/Larp-jason/releases)

| Download | Use |
|---|---|
| [FULL package](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/Larp-jason-v1.1-windows-amd-FULL.zip) | First installation; ~139.5 MB, includes runtimes |
| [UPDATE package](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/Larp-jason-v1.1-windows-amd-UPDATE.zip) | Existing v1.0 or LarpCity v1.3.1-amd installations; ~12.6 MB |
| [SHA256SUMS.txt](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/SHA256SUMS.txt) | Integrity verification |
| [Source patch](https://github.com/JIMMY09272004/Larp-jason/releases/download/v1.1/Larp-jason-v1.1.patch) | Release changes |

## Features and fixes

| Feature | Details |
|---|---|
| Upstream base | LarpCity v1.3.1-amd stable (v1.0 used rc.4) |
| FSR pacing | LARP (built-in) or AMD Swapchain 4.0.0 |
| FSR components | FidelityFX SDK 2.4; FG 4.0.2 (up to 2x); SR headers 4.1.1, driver runtime up to 4.1.2 where supported |
| DLSS pacing | LARP (default) or VODKA 0.6.3 (Streamline SDK 2.14.16); higher frame-generation multipliers depend on GPU and driver support and are not comprehensively validated for this build |
| Live status | F10 displays active pacer, version, multiplier and fallback reason in all 11 languages; 250 ms automatic refresh |
| Runtime transitions | Automatically reattaches AMD Swapchain when returning to FSR upscaling + FSR FG + SDR |
| Stability fixes | Cleans stale DXGI references, avoids overlapping FidelityFX FG contexts and premature permanent failure flags |
| Launcher | Borderless fullscreen by default; 30/40/60/160 FPS targets |
| Input | Inherits upstream DualSense HID, rumble, adaptive triggers, button prompts and keyboard/mouse support |

Frame pacing controls presentation timing and the interval between displayed frames. A different pacer does not guarantee higher native FPS; smoothness and compatibility depend on hardware, drivers and settings.

## Installation

### First installation (FULL)

1. Extract the FULL archive, keeping its `Larp/` folder structure.
2. Run `configure.cmd` and select your own lawfully obtained, unpacked game directory.
3. Launch `series-x.cmd` (suggested for 16 GB+ VRAM) or `series-s.cmd` (a starting point for 8–12 GB VRAM).
4. Wait for shader/pipeline compilation to finish, then open F10 for graphics and frame generation settings.

### Updating an existing installation (UPDATE)

1. Close the application and back up your existing Larp directory.
2. Extract the UPDATE archive into the parent of your existing `Larp` folder and replace files. Avoid nesting `Larp/Larp`. For renamed installations, copy the contents of the archive's `Larp/` folder into the actual installation directory.
3. **UPDATE includes and replaces options.ini and launch.ps1.** Back up those files and reapply personal settings after updating. Arbitrary FPS targets from older versions may not be accepted.
4. The package does not contain `data/`, `cache/`, `logs/`, `game-dir.txt`, `controls.ini`, `user.env` or `user.ps1`; normal overlay updates do not replace these files.

Shader cache: the release build notes indicate no rebuild is required when updating from v1.0 or LarpCity v1.3.1-amd. A full first-launch rebuild is expected from v1.3.0 or earlier. Driver and cache compatibility may affect actual behavior.

## F10 frame pacing setup

Classic menu: F10 → Graphics → below Frame Generator. New menu: F10 → Frames → Frame Generation section.

| Suggested starting setting | AMD Radeon | NVIDIA RTX |
|---|---|---|
| Upscaler | FSR | DLSS |
| Frame generator | FSR | DLSS |
| Multiplier | 2x (maximum 2x) | Start at 2x; higher modes depend on hardware |
| Pacer | AMD Swapchain | VODKA (Streamline) |
| Render scale | Quality | Quality |
| Output | SDR | As supported by hardware and settings |

- In Classic F10, press Enter/controller A to edit, use directional input to select, and press Enter/A again to confirm; Esc/B cancels.
- Restart the application after changing the pacer selection. F10 reports the actual active pacer and version.
- AMD Swapchain requires SDR. HDR falls back to LARP; returning to FSR + FSR + SDR automatically reattaches AMD Swapchain.
- Mixed upscaler/generator combinations or disabled upscaling lock pacing to the launcher default while preserving saved choices.
- If unstable, switch to LARP pacing and restart. The included `配速器說明.md` provides additional details.

## Frame rate, controller and advanced settings

```ini
; options.ini
frame_rate = 160
stream_budget = default
fsr_fg_version = default
```

Supported frame-rate targets are 30, 40, 60 and 160. The 160 FPS target is experimental, not a guarantee of delivered FPS. If game speed, timing or stability is affected, try 60, 40 or 30. The default FSR FG version is selected by the driver; try 3.1 for troubleshooting if needed. Check F10 and logs for the actual loaded version.

Borderless mode, DualSense adaptive triggers and trigger rumble are enabled by default; prompts are automatic. Place personal overrides in `user.env` (e.g. `LARP_PROMPTS=playstation`) or `user.ps1`, following the examples in FULL. Restart after changes.

## Troubleshooting and verification

- Launch failure: verify full extraction, game path, GPU drivers and the [Visual C++ x64 Redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).
- Uneven frame generation: inspect F10's active pacer, multiplier and HDR state; try LARP pacing or a lower target.
- Controller not responding: wait for pipeline compilation, then test without Steam Input or DS4Windows intercepting input.
- Report issues in [this fork's Issues](https://github.com/JIMMY09272004/Larp-jason/issues) with version, GPU/driver, CPU, RAM, settings and privacy-reviewed logs (`logs/play.log` or an archive from `bin/larp.exe zip-logs`).

Verify downloads with PowerShell: `Get-FileHash .\Larp-jason-v1.1-windows-amd-FULL.zip -Algorithm SHA256` and compare with SHA256SUMS.txt. Checksums are published with the release. Comprehensive v1.1 gameplay, cross-GPU and performance validation is still pending; earlier performance observations should not be treated as v1.1 benchmarks.

## Upstream documentation and source

- [Upstream documentation: setup, troubleshooting, controllers and environment variables](https://github.com/larpcity/larp/tree/release/amd-v1.3.1/docs)
- [Original upstream README retained in this repository's history](https://github.com/JIMMY09272004/Larp-jason/blob/49ebe256a9d21bef44d7aff40e8501ec8a87b12d/README.md)
- v1.1 upstream base: `87f901788e88df0760a3dc486fed022a2755e2e5`; build commit recorded in SOURCE.txt: `15f8847095a0c3f99c47440dfebbc3375a4dba8e`.
- **Source synchronization status:** the public main branch and v1.1 tag still contain the older baseline; the exact build commit has not yet been published. GitHub's automatically generated Source code ZIP is therefore not the corresponding v1.1 build source. The release patch is available above; complete build reproduction remains unverified.

## Special thanks

- **[LarpCity](https://github.com/larpcity/larp)** — primary upstream foundation; thanks to its maintainers and contributors.
- **[larp-amd](https://github.com/iceboerg00/larp-amd)** — thanks to iceboerg00 and the AMD community for Radeon compatibility, FSR frame generation and pacing work and inspiration.
- **[VODKA](https://github.com/skuza-oss/vodka)** — thanks to skuza-oss and contributors; the DLSS pacing path is adapted from VODKA v0.6.3 (b419376, GPL-3.0).
- **[AMD FidelityFX](https://gpuopen.com/fidelityfx/)** and **[NVIDIA Streamline](https://github.com/NVIDIAGameWorks/Streamline)** — SDKs and related technologies.

The original upstream acknowledgements are preserved below.

## Credits, Contributors & License

### Upstream Foundations
- **CNF (`larp` commit `1c2a608`, `GPL-3.0-or-later`)** — original `larp` base preserved untouched on the [`stock-original`](https://github.com/larpcity/larp/tree/stock-original) branch.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors (`GPL-3.0-or-later`).
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) for DualSense HID, button prompts, `nv-profile`, HDR10, exposure, AMD `amdxc64` fixes, phone audio, direct mouse camera, and Z-ROX controller hold.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (`GPL-2.0-only`) as behavioral reference.

### Community Contributors & Maintainers
Huge thanks to everyone whose PRs, debugging, DRED/RGD captures, and hardware testing made LarpCity possible:
- **Core Reviewers, GPU, Shaders, Memory & Stability:** `@vanya890`, `@ZerefDragnee1l`, `@Kal0s-design`, `@weidana678-star`, `@snakeed`, `@erdtreefaithful`, `@yyc160`, `@kadiratesdev`, `@ambrosia-works`, `@Lakanya`, `@smacket-dev`, `@prikhi`, `@SteamEngineAmur`, `@ExzoTikStyle`, `@unluckiestly`, `@mikakod`, `@az1111mb`, `@HolyRoses`, `@DriifterSelf`, `@Logan1h`, `@iws322112`, `@rtho782`, `@kirksw`, `@talfour`, `@Sans0001010`, `@owsware`, `@Bud-Open`, **Mitto** (`drawn-pipelines.txt` hot-PSO residency design).
- **AMD RDNA Debugging, Live-Quads Breakthrough & Community Forks:** `@Dyll-Dot`, `@Skilletz-ttv`, `@Spo7ty`, `@iceboerg00` (`larp-amd`), `@Bov3rs` (`larp-amd`), `@Zelbrad` (`VIda-LARP`), `@StormicK` (`larp-amd-linux`), `@MrStuffnStuff` ([`MrStuffnStuff/larp-amd-linux`](https://github.com/MrStuffnStuff/larp-amd-linux)).
- **Linux / SteamOS / Proton:** `@cadae`, `@r32601366`.
- **Controls, Input, Ultrawide, UI & Localisation:** `@greedtv92`, `@IndianStalker`, `@Kassadd`, `@860776819`, `@Logard0`, `@Lynat1k`, `@Wraithstalker90`, `@H-Bole`, `@Magn-coder`, `@SheppardX`, `@Omnicrash`, `@compl3xity1337`.
- **Fluxer Community Moderators:** **Xinsys** (`Xinsys#6772`) and **NotPecunia** (`9soqko#7988`).

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).


Third-party components, including the adapted VODKA code and redistributed SDKs/DLLs, retain their respective licenses and copyright notices. See the release package license files, SOURCE.txt and BUILD.txt. This is an independent community fork.
