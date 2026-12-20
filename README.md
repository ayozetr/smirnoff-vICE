# smirnoff-vICE

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/ayozetr)

smirnoff-vICE is an Xbox Series compatibility layer for Windows x64 and Linux (through Proton), tuned for NVIDIA cards on Linux. It is based on VODKA v0.8.1 and runs the title from a copy you supply. **It ships no game files.** You need your own copy of the game, build 1.0.2.1.

> Status: experimental. Branch builds are kept as GitHub Actions artifacts; there are no releases yet.

## What is different from VODKA

All the changes are aimed at NVIDIA GPUs under Proton, tested on an RTX 3060 12 GB:

- **Faster launches on NVIDIA under Proton.** The title ends with `ExitProcess` under Wine, so the driver keeps its shader disk cache instead of rebuilding about 7,000 pipelines on every launch.
- **2 GiB NVIDIA shader heap under Proton**, set through `DXVK_NVAPI_DRS_SETTINGS`.
- **Linux GPU environment defaults** from LarpCity's Linux scripts: NVIDIA NVAPI, device filters, an isolated shader disk cache and Proton vkd3d checks.
- **Keyboard prompts that match the keys.** Prompts and actions no longer flip between the Standard and Classic layouts, a held key no longer switches prompts to key caps, pilot prompts show the flight keys (W/S throttle, Shift/Ctrl pitch, Q/E yaw, G gear), the wheel keeps a key for pad X and mouse-button prompts show a mouse.
- **Number-pad keys for stuck prompts.** With `LARP_RAW_PAD_KEYS=1` (and Num Lock on), Num2, Num6, Num4 and Num8 press the controller's A, B, X and Y for prompts that ignore every other key.
- **Linux desktop fixes:** the game fills the monitor without taking Wine's console window with it, the screen does not lock or blank while playing, a Native Wayland option and opt-in Gamescope, stricter memory checks, and Proton crash records in diagnostics.
- **Shader translator fixes** for shadow samplers and for a mesh loop that could hang the GPU.
- **smirnoff-vICE throughout:** the launcher, its shortcut, the F9 and F10 panels, the game window and the startup messages, in the Smirnoff Ice colours. The launcher also reports the NVIDIA driver version on Linux.
- **No crash when Wine lacks a Winsock export.** Proton's `ws2_32.dll` has no `GetAddrInfoExA` or `WSAConnectByList`; the layer now returns an error instead of stopping the game.
- **Opt-in VRAM tuning for 12 GB cards:**

| Variable | Effect |
|---|---|
| `LARP_TIGHT_RESERVE=1` | On cards with a budget of 12 GiB or less, the streamed-texture reserve is an eighth of the budget (768 MB to 2 GB) instead of a sixteenth. |
| `LARP_KEPT_TRIM_LARGEST=1` | When kept textures must give memory back, the largest of the 32 oldest leaves first, so fewer textures are streamed back in. |

Both are off unless set, and neither changes the pipeline cache.

## Requirements

- Your own copy of the game (Xbox Series build 1.0.2.1).
- A Direct3D 12 GPU with ray tracing, Shader Model 6.6 and Resource Binding Tier 3. Tested on an NVIDIA RTX 3060 12 GB.
- On Linux: Proton Experimental (or GE-Proton 11-16 or newer) and `umu-run`.
- An x86-64-v3 CPU (AVX2).

## Running on Linux

Run the first-time setup, then launch the game through `linux/run.sh`. It needs `PROTONPATH` and the path to your game's `game_scarlett_master.exe`:

```bash
bash linux/setup.sh --install-compiler
bash linux/setup.sh --check
export PROTONPATH="$HOME/.local/share/Steam/steamapps/common/Proton - Experimental"
bash linux/run.sh "/path/to/game_scarlett_master.exe" -- --console series-s
```

See [linux/README.md](linux/README.md) for the full Linux guide. The log goes to `~/.cache/svice/last-run.log`.

A starting point for a 12 GB NVIDIA card at 1080p:

```bash
export LARP_RESOLUTION=1920x1080
export LARP_UPSCALER=dlss
export LARP_UPSCALER_SCALE=0.5   # a number: 0.67 quality (the Series S default), 0.58 balanced, 0.5 performance
export LARP_FRAME_RATE=60
```

## Building

The layer is written in Rust and targets `x86_64-pc-windows-msvc` (Rust 1.98.1, pinned in `rust-toolchain.toml`). The `Build` workflow compiles `main` and every working branch on GitHub Actions (`windows-2025` for `svice.exe`, `ubuntu-22.04` for the native Linux launcher) and keeps `svice-win64.zip` and `svice-linux-x86_64.tar.gz` as artifacts of the run for 14 days.

## Support

If smirnoff-vICE is useful to you, you can support it on [Ko-fi](https://ko-fi.com/ayozetr).

## License and credits

smirnoff-vICE is licensed under **GPL-3.0-or-later**. It is a modified version of VODKA v0.8.1, itself a fork of larp; all the changes are listed in the git history. Third-party source keeps its upstream notices. Each binary release must come with access to the complete corresponding source for that exact build. See [LICENSE](LICENSE).

- **VODKA** and its contributors provided the source base for this project (v0.8.1).
- Pull requests to VODKA by **HombaGay420** (#3844, #2680), **eth0ws** (#2769), **MarcosRiper** (#3952, #3944, #4122), **justlacia** (#4381), **ripsnortntear** (#3724), **notanhour** (#4239), **hodenbaer** (#3420, #4070), **felipe222** (#4257), **Hinterhaeltiger** (#3205), **troyhayes** (#2522), **rinsrevenge** (#3940), **60un** (#2868), **AAsobu** (#4460), **sanleesam** (#3782), **ESPNex** (#4412), **openmubr** (#4584), **VGLALALA** (#4573) and **Bungeetaco** (#4534) are included. [docs/UPSTREAM.md](docs/UPSTREAM.md) lists what each one does and what was left out.
- **larp-gtx-edition**, by Ozan Balci (GPL-3.0), provided the VRAM tuning behind `LARP_TIGHT_RESERVE` and `LARP_KEPT_TRIM_LARGEST`.
- **VIne-xmem**, by Tim van Oudheusden (GPL-3.0), provided the `GetAddrInfoExA` fallback.

Credits carried over from VODKA:

- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **[@frizzynero](https://github.com/nerofrizzy)** (GitHub nerofrizzy) contributed the ideas and implementation behind the shader cache write fallback and opt-in sun-shadow tile packing adapted from [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1).
- **oVolkra** (VODKA #991) corrected the layout of 3D texture mip levels across depth blocks in VODKA and [LarpCity](https://github.com/larpcity/larp/pull/4123).
- **wh0am-i** (VODKA #1314) contributed the design for retaining warm pipeline lists across configurations.
- **borxR** (VODKA #1324) contributed save read size checks.
- **YCX81** (VODKA #1327) contributed launcher diagnostics for fatal missing imports.
- **CreativeNa** (VODKA #1323) reported a compiler compatibility problem in two replacement shaders.
- **[VGLALALA](https://github.com/VGLALALA/vodka-rdna/pull/63)** identified five pixel shaders for the optional Radeon discard workaround.
- **[joshdude/PengVIn](https://git.gtahub.st/joshdude/PengVIn)** (GPL-3.0-or-later) provided the basis for Linux PCIe and Resizable BAR diagnostics, log search that ignores ANSI escape sequences, and the sharded texture layout cache.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** (GPL-3.0-or-later): **EmanuelErnesto** provided single-pass mip-0 detiling and direct plain-file DirectStorage reads (larp-more-better PR #219).
- **[geektechniquestudios](https://github.com/larpcity/larp/pull/2998)** developed the fog tile bounds fix, ported to VODKA by **rinsrevenge** (VODKA #404).
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing shader/hook strips (`depth_of_field`, `vignette`, `aim_vignette`, `dark_edges`, originally by way of VIda and ZiZc3's VI-Patch) ported from `v2026.12.04.01`. Darner also provided the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- **larp (CNF build)** and its contributors provided the direct source base for this fork. [CNF-larp-GTA-6](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification by the launcher and `scripts/get-runtimes.ps1`, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).
