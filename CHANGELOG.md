# Changelog

## 0.9.0 - NVIDIA on Proton fixes, 12 GB VRAM tuning and smirnoff-vICE branding

**Upgrade from v0.8.1.** The shader cache is rebuilt once on the first launch: two shader translator fixes change its key. Settings, saves and the prefix stay as they are.

### NVIDIA on Linux (Proton)
- End the title with `ExitProcess` under Wine, so the NVIDIA driver commits its shader disk cache instead of rebuilding about 7,000 pipelines on every launch (VODKA #3844, by HombaGay420).
- Raise NVIDIA's shader heap to 2 GiB under Proton through `DXVK_NVAPI_DRS_SETTINGS=0x1ABC0F=0x80000000`, since NVAPI's DRS database is not available there (VODKA #2769, by eth0ws).
- Port LarpCity's Linux GPU defaults to `linux/run.sh`: NVIDIA NVAPI, device filters, an isolated NVIDIA shader disk cache and Proton vkd3d checks (VODKA #3952, by MarcosRiper).
- Do not blank the screen while playing (VODKA #3724, by ripsnortntear), and ask the desktop not to lock it while Play runs (VODKA #3205, by Hinterhaeltiger).
- Fill the monitor with `linux/fullscreen.py` so a desktop panel leaves no borders (VODKA #4257, by felipe222); Wine's console window is left alone, so it can still be minimised.
- Add a Native Wayland option for Proton (VODKA #4239, by notanhour) and an opt-in to play through Gamescope (VODKA #3420, by hodenbaer).
- Check memory, swap, `vm.max_map_count` and the open-file limit more strictly, and raise the soft open-file limit in `linux/run.sh` (VODKA #3944, by MarcosRiper).
- Recover truncated exit codes and keep Proton's `last-run.log` and crash records in Linux diagnostics (VODKA #4122, by MarcosRiper), and recover the shader preparation summary from `LARP_LOG_FILE` (VODKA #4584, by openmubr).
- Report the NVIDIA driver version in the launcher's System page.
- Do not stop the game when Proton's `ws2_32.dll` lacks `GetAddrInfoExA` or `WSAConnectByList`. Both calls now return `WSAEOPNOTSUPP` (adapted from VIne-xmem, by Tim van Oudheusden).

### VRAM on 12 GB cards
- Add `LARP_TIGHT_RESERVE=1`: on cards with a budget of 12 GiB or less, the streamed-texture reserve is an eighth of the budget (768 MB to 2 GB) instead of a sixteenth (adapted from larp-gtx-edition, by Ozan Balci).
- Add `LARP_KEPT_TRIM_LARGEST=1`: when kept textures must give memory back, the largest of the 32 oldest leaves first, so fewer textures are streamed back in (adapted from larp-gtx-edition, by Ozan Balci).
- Recheck the kept-texture limit after a budget refresh in the same frame (VODKA #4381, by justlacia).
- Keep DLSS Super Resolution resident by default instead of re-creating it on a Ray Reconstruction fallback, which froze smaller cards for seconds; `LARP_DLSS_KEEP_SR=auto` restores the 0.8.0 behaviour (VODKA #4412, by ESPNex).
- Both new variables are off unless set and leave the pipeline cache as it is.

### Controls
- Switch automatic prompts to key caps only on a new key press, so a held key no longer flips them (VODKA #2680, by HombaGay420).
- Keep the last good on-foot pad layout instead of falling back to Classic, so prompts and keys no longer flip between the Standard and Classic layouts (VODKA #2522, by troyhayes).
- Show the flight keys in pilot prompts: W/S throttle, Shift/Ctrl pitch, Q/E yaw, G landing gear (VODKA #3940, by rinsrevenge).
- Keep a key for pad X at the wheel when Space is the handbrake (VODKA #2868, by 60un), and draw a mouse icon for prompts on mouse buttons (VODKA #4460, by AAsobu).
- Add `LARP_RAW_PAD_KEYS=1`: with Num Lock on, number-pad keys press controller buttons (Num2 A, Num6 B, Num4 X, Num8 Y, Num5 D-pad right, Num7/Num9 LB/RB) for story prompts that ignore every other key (VODKA #3782, by sanleesam).

### Security
- Update the launcher's `zip` crate from 4.6 to 9.10, which fixes three advisories in ZIP parsing: entries whose two headers disagree (critical), unbounded symlink targets and AES entries cut short. The launcher reads ZIP archives for updates and runtimes.

- The launcher checks for and downloads updates from GitHub only. VODKA's fallback mirror pointed at a git.gtahub.st account this project does not own, so anyone registering that name could have offered the launcher an update.

### Shaders
- Comparison samplers replace their reduction type instead of OR-ing it, so a minimum-reduction shadow sampler no longer becomes a maximum one (VODKA #4573, by VGLALALA).
- Mesh programs whose loop reaches the iteration limit leave through the loop's own exit, so they no longer skip `SetMeshOutputCounts` and hang the GPU (VODKA #4534, by Bungeetaco).

### Project
- The files are renamed: the runtime is `svice.exe`, the launcher `svice-launcher` (`svice-launcher.exe` on Windows), and the packages `svice-win64.zip` and `svice-linux-x86_64.tar.gz`, whose top folder is `svice/`. On Linux, settings, saves, the prefix and caches go in `svice` folders (`~/.config/svice`, `~/.local/share/svice`, `~/.cache/svice`); while those do not exist, existing `vodka` folders keep being used, so nothing has to be moved.
- The launcher is now smirnoff-vICE: its own app identifier, window title, release checks against this repository and a Ko-fi link to ko-fi.com/ayozetr. Settings and saves from a previous VODKA install on Linux are still found and imported.
- The NVIDIA Reflex 2 Frame Warp runtime (`nvngx_latewarp.dll` 310.7, NVIDIA-signed, same SHA-256) is served from this repository's `latewarp-310.7` release.
- The F9 and F10 panels, the shader progress notice, the game window's title, the startup errors and the desktop shortcut say smirnoff-vICE, in its colours, with an "S" mark until the project has a logo.
- Shader packs are built in CI with the pinned DXC 1.8.2502.11 (VODKA #4070, by hodenbaer); `main` and every working branch are built and packaged as run artifacts.
- New README, changelog, contributing guide, issue forms and [docs/UPSTREAM.md](docs/UPSTREAM.md), which lists the upstream work brought in and left out.

## 0.8.1 - Initial import of VODKA v0.8.1

The starting point of smirnoff-vICE: the source of VODKA v0.8.1 (commit `da4549a`), unchanged. VODKA is a GPL-3.0-or-later fork of larp, an Xbox Series compatibility layer for Windows x64 that also runs on Linux through Proton. Its history up to this version stays with the VODKA project.
