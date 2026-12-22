# smirnoff-vICE

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/ayozetr)

smirnoff-vICE is an Xbox Series compatibility layer for Windows x64 and Linux (through Proton), tuned for NVIDIA cards on Linux. It is based on VODKA v0.8.1 and runs the title from a copy you supply. **It ships no game files.** You need your own copy of the game, build 1.0.2.1.

> Status: experimental. The latest version is [1.0.0](https://github.com/ayozetr/smirnoff-vICE/releases/latest).

## Download

Each [release](https://github.com/ayozetr/smirnoff-vICE/releases) carries `svice-win64.zip` for Windows, `svice-linux-x86_64.tar.gz` for Linux and `SHA256SUMS.txt` to check them. Builds of `main` and of working branches are kept as GitHub Actions artifacts for 14 days (see [Building](#building)).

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

## Tested on

| | |
|---|---|
| GPU | NVIDIA GeForce RTX 3060, 12 GB |
| Driver | NVIDIA 620.85.02 (open kernel modules) |
| CPU and memory | AMD Ryzen 9 5900X (12 cores, 24 threads), 32 GB |
| Operating system | CachyOS, Linux 7.3.8-1-cachyos, KDE Plasma 6.8 on Wayland |
| Proton | Proton Experimental `experimental-11.0-20261209`, through `umu-run`, with ntsync |
| Game | Xbox Series build 1.0.2.1, Series S profile, 1920x1080, DLSS, 60 FPS cap, `--stream-budget 3000` |

### Results on that machine

Frame rate in the open world, from the runtime's per-frame log: the median and the slowest tenth of 5-second samples that draw more than 2,000 calls a frame (menus and loading screens left out).

| Layer | Date | Internal resolution (DLSS) | Median FPS | Slowest 10% | Max |
|---|---|---|---|---|---|
| LarpCity v1.3.1 | 2026-12-13 | 960x540 (Performance) | 24.5 | 19 | 34 |
| VODKA v0.7.0 | 2026-12-14 | 960x544 (Performance) | 26 | 19 | — |
| **smirnoff-vICE (development build)** | 2026-12-19 | **1280x720 (Quality)** | **30.1** | **23.1** | 48.7 |

Each figure covers about the first half hour of play. These are normal play sessions, not a repeatable benchmark: the scenes differ. smirnoff-vICE ran at a higher internal resolution than the other two, which costs it frame rate. The GPU was at 98-99% in every run. The VODKA v0.7.0 figure is one reading of the F9 panel in the same scene as LarpCity. No session had a GPU fault.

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
export LARP_UPSCALER_SCALE=performance   # or a number: 0.67 quality (the Series S default), 0.58 balanced, 0.5 performance
export LARP_FRAME_RATE=60
```

## Discord Rich Presence

Discord Rich Presence is on by default: turn it off in the launcher's Game tab (**Discord Rich Presence**) or with `LARP_DISCORD=0`. Discord shows the game's name with the session time, what you are doing (on foot, driving a named car, flying, in a cutscene or the menus), the character and the frame rate, and a **Download** button that opens this repository. Three switches below it (or `LARP_DISCORD_HIDE`, a comma list of `activity`, `character` and `fps`) leave parts out; with all three off only the game and the time show. Discord does not show your own buttons to you, only to others. On Linux, `linux/run.sh` passes the presence on to the desktop Discord client (native, Flatpak or Snap) with `linux/discord_presence.py`, since Proton does not connect the game to it. `LARP_DISCORD_CLIENT_ID` uses another Discord application and `LARP_DISCORD_IMAGE` names one of its art assets for the large picture.

## Building

The layer is written in Rust and targets `x86_64-pc-windows-msvc` (Rust 1.98.1, pinned in `rust-toolchain.toml`). The `Build` workflow compiles `main` and every working branch on GitHub Actions (`windows-2025` for `svice.exe`, `ubuntu-22.04` for the native Linux launcher) and keeps `svice-win64.zip` and `svice-linux-x86_64.tar.gz` as artifacts of the run for 14 days.

## Support

If smirnoff-vICE is useful to you, you can support it on [Ko-fi](https://ko-fi.com/ayozetr).

## License and credits

smirnoff-vICE is licensed under **GPL-3.0-or-later**. It is a modified version of VODKA v0.8.1, itself a fork of larp; all the changes are listed in the git history. Third-party source keeps its upstream notices. Each binary release must come with access to the complete corresponding source for that exact build. See [LICENSE](LICENSE).

smirnoff-vICE stands on VODKA, larp and the work of many people: see [docs/CREDITS.md](docs/CREDITS.md) for every credit and [docs/UPSTREAM.md](docs/UPSTREAM.md) for the pull requests brought in.
