# Credits

smirnoff-vICE is a modified version of VODKA v0.9.2, itself a fork of larp. Third-party source keeps its upstream notices; the licences that ship with a build are in `licenses/`. The VODKA pull requests brought in, with what each one does, are listed in [UPSTREAM.md](UPSTREAM.md).

## smirnoff-vICE

- **VODKA** and its contributors provided the source base for this project (v0.8.1, then v0.9.0, v0.9.1 and v0.9.2).
- Pull requests to VODKA by **HombaGay420** (#3844, #2680), **eth0ws** (#2769), **MarcosRiper** (#3952, #3944, #4122), **justlacia** (#4381), **ripsnortntear** (#3724), **notanhour** (#4239), **hodenbaer** (#3420, #4070), **felipe222** (#4257), **Hinterhaeltiger** (#3205), **troyhayes** (#2522), **rinsrevenge** (#3940), **60un** (#2868), **AAsobu** (#4460), **sanleesam** (#3782), **ESPNex** (#4412), **openmubr** (#4584), **VGLALALA** (#4573) and **Bungeetaco** (#4534) are included. [UPSTREAM.md](UPSTREAM.md) lists what each one does and what was left out.
- **larp-gtx-edition**, by Ozan Balci (GPL-3.0), provided the VRAM tuning behind `LARP_TIGHT_RESERVE` and `LARP_KEPT_TRIM_LARGEST`.
- **Vodka Continued**, by ClemEsBot1 and contributors (GPL-3.0-or-later), carries VODKA on after v0.9.2; its engine and launcher fixes are brought in, each credited by name in the commits: Ibn_razzi, Ibn-batutta, hombx, rodziggy, lixonik, Sanjxz, grosterr, samblian, recompdev, ERROR890, xicvz, zDiazG, vanya890, Habib, FIocker, finn, Nikita, imbusy, corych and others. **c0ldpiston** wrote the FSR 3.1 frame generation fixes for the car, its shadow and the screen edges. [Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued).
- **AMD FidelityFX SDK 2.4.0** (MIT): 13 source files, patched, for the frame generation fixes; its notice ships in `licenses/D3D12MA-NOTICES.txt`.
- **VIrage**, by VIrage-bench (GPL-3.0), is the Benchmark, downloaded from its own v0.7.3 release. [VIrage](https://github.com/VIrage-bench/VIrage).
- **VIne-xmem**, by Tim van Oudheusden (GPL-3.0), provided the `GetAddrInfoExA` fallback.
- **Saira Condensed** (Omnibus-Type) and **Barlow** (Jeremy Tribby), both SIL Open Font License 1.1, are the launcher's fonts.

## Carried over from VODKA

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
- **larp (CNF build)** and its contributors provided the direct source base for this fork. [CNF larp](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification by the launcher and `scripts/get-runtimes.ps1`, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).
