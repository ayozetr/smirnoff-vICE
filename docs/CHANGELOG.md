# Changelog

## 1.4.0 - Vodka Continued 1.1.4 and Tequila v0.8.2

The fixes Vodka Continued gathered from 1.1.2 to 1.1.4 for the renderer this project uses, and Classic fixes from Tequila up to v0.8.2. Their new native renderer, path tracing and multiplayer are left out.

**Upgrade.** The first start is a cold one, once: on Linux because `VKD3D_CONFIG` changes, and on Windows with NVIDIA because the ray tracing shaders change (see below).

### From Vodka Continued
- A crash about 12 seconds after the start: the game now waits for frame pools that are not set up yet, and a missing script list answers 0 (by Sanjxz, from Darner by trustno1-coder). `LARP_SCRIPT_GUARD=0` turns the list guard off.
- A crash in dense traffic when a draw record pool runs full: the pool is larger and an empty take returns nothing instead of stopping the game. `LARP_RECORD_POOL=0` and `LARP_POOL_FULL_GUARD=0` turn them off. If its code is not as expected, the game starts without it.
- DLSS frame generation: presenting, its options and its state no longer overlap, and empty picture sizes are no longer passed on (by Sanjxz).
- Shaders the start left out for want of memory are loaded in the background once the world runs (`LARP_PRELOAD_LATER=0` turns this off).
- Ray tracing on NVIDIA can read triangle corners from the driver's own structures, which saves video memory, after a short test at the start. On by default on Windows; off under Proton unless `LARP_RT_NVAPI_NATIVE=1`.
- Video memory: tighter texture blocks, textures nobody uses are lowered sooner when the card is short, and freed memory is given back faster (by Sinkleberg).
- Logs no longer contain the user name from folder paths, and slow frames are summed up: up to three in five seconds, freezes of 300 ms or more always (`LARP_HITCH_MS` writes each again).
- The mouse cursor shows on the weapon wheel (idea and boxes from PengVIn by joshdude), and a DualSense over Bluetooth rumbles again when its haptics are silent.
- Optional, off by default: stereo sound through Windows' normal output for equalizers (`LARP_STEREO_AUDIO=1`, by S3RAPH-1M), and a limit for the driver's shader compiler threads (`LARP_DRIVER_CORES`).
- Switches that are on by default now also take `false` and `no` to turn them off.
- About fifty small savings in processor time (by Ibn_razzi and Sinkleberg).
- Launcher: AMD Anti-Lag 2 under Input delay, VISE packages listed with a switch each, a Max Quality preset, MFG-Unlocker 1.8.1, advice when the processor is the limit, presets that say what they remove and no longer turn frame generation on.
- Launcher, crash cards: a crash inside a mod names the file, a USB or Bluetooth device that does not answer is recognised, NVIDIA's 621 drivers are named after a DLSS frame generation crash on Windows (617.42 is advised), and `0xC0000409` is located from Windows' own log.
- Launcher: a blocked update download says why, a remembered folder that is gone no longer stops the start, Linux reports ask for the Proton and vkd3d-proton versions, and the mods that loaded or failed are counted once per game.

### From Tequila
- Linux: `no_descriptor_heap` is added to the default `VKD3D_CONFIG`. On NVIDIA, vkd3d-proton's descriptor heap path made saved pipelines compile again on warm starts (by Taylor Beeston). A `VKD3D_CONFIG` of your own is used as it is.
- Weather (with `LARP_WEATHER_FIX=1`): a used cheat no longer stops the stuck-weather check, and the weather fades back to the schedule over two minutes (`LARP_WEATHER_SMOOTH=0` turns the fade off).
- `LARP_WEATHER=varied` shows every weather in turn, without the weather fix (from Darner).
- Films begin black instead of green (`LARP_FILM_BLACK=0` turns this off).
- DLSS: the plain upscale used when Ray Reconstruction misses a frame no longer turns an infinite value into a bright spot.
- Launcher, Mods: VISE 1.2.1 (by letilav0) can be installed with one switch, as in Tequila v0.8.2. It is off by default. Turning it on downloads VISE's own release, checks its SHA-256 and puts it beside `svice.exe`; turning it off parks it again, and Remove VISE takes back the files the launcher put there. On Linux, Proton is told to load VISE's `xinput1_4.dll` while it is on.
- **RenoDX HDR**, next to HDR10: HDR is now **Off**, **HDR10** or **RenoDX HDR** in the launcher and in F10 (`hdr = renodx` in `settings.ini`, or `LARP_HDR=renodx`). It uses the RenoDRT tone mapping of RenoDX by clshortfuse: bright highlights roll off softly and keep their colour, and shadows keep their contrast. The interface is left as it is. HDR10 stays exactly as it was, and Off is still the default. On Linux, HDR needs HDR turned on in the desktop and Proton's HDR path (for example `PROTON_ENABLE_HDR=1` with GE-Proton in a Wayland session).
- Offline achievements, off by default: turn them on in the launcher's new Achievements page (or Settings, Game). The game's own achievements are kept on this PC in the data folder (`7952987A/achievements.json`), a small notice with a chime shows when you earn one, and the page lists all 54 with your progress. Nothing is sent anywhere. Its size, place and sound are chosen on the page. Only the current game version is recorded.

## 1.3.0 - VODKA v0.9.2 base

smirnoff-vICE now builds on VODKA v0.9.2, with the fixes Vodka Continued gathered after it and a few from Tequila. Our own changes stay on top.

**Upgrade from 1.2.0.** The first start is a cold one, once: the list of warm pipelines is now keyed by the pipeline code, so it survives later updates. Seven lamp shadow shaders are rebuilt, and the Benchmark downloads VIrage again. Replace `svice.exe` and `shader-replace/` together. Settings, saves and the prefix stay as they are.

### From Vodka Continued
[Vodka Continued](https://git.gtahub.st/ClemEsBot1/vodka-continued) carries VODKA on. Its fixes after v0.9.2 are brought in, with this project's names, updater and launcher kept.
- **FSR 3.1 frame generation:** the player's car and its shadow no longer smear at the rear bumper, and the band along the screen edges while the camera moves is gone (by c0ldpiston). `LARP_FG_CAR_FIX=0` and `LARP_FG_EDGE_FIX=0` turn the two parts off. They are hooked in only when FSR frame generation is asked for at start; turned on later in F10, it runs with AMD's own passes until the next start.
- One particle effect could stop the graphics card, for example at explosions; it is capped now (by samblian).
- On a nearly full card the game's most used data stays on the card instead of moving to the PC's memory (after Baphomet's work on Darner).
- No more dark squares in ray-traced lamp shadows above Low. The 7 shaders involved are rebuilt on the first start.
- NVIDIA: the first use of a new pipeline takes turns between threads, against a driver crash with DLSS frame generation.
- Raw reflections at native 4K, very bright reflection spots, DLSS sampling, hair strand width at low frame rates, mesh dispatch and read-back fixes, and about fifty small savings for the processor.
- The pipeline list kept warm survives updates that leave the pipeline code alone; the first start after this update is a cold one.
- Launcher: clearer crash messages, a wait for a sleeping NVIDIA card on Linux, frame generation no longer locked off on Linux (the old lock is removed once, so check Settings → Display after updating), prepared shaders remembered after a restart, the uw-options.ini size in the VRAM estimate, and serde_json 1.0.157 (RUSTSEC-2026-0650).

### From VODKA v0.9.2
- Frame pacing: the FPS limiter splits its wait between the game's flip and the final Present, on one deadline, so small timer delays no longer shift the whole schedule (`LARP_PRESENT_GATE=0` waits entirely at the flip).
- DualSense over USB and Bluetooth: adaptive triggers, vibration, haptics, light bar, the controller's speaker, and button remapping for on foot, driving, boats, aircraft and drones.
- Separate DLSS Super Resolution and Ray Reconstruction presets.
- Mouse and keyboard prompts drawn as pictures in the launcher's accent colour.
- The launcher: choice of display, playtime, mod profiles and mod update checks, and a Vietnamese translation.
- The launcher's updates stay as in this project, and the Benchmark downloads from VIrage's own release; v0.9.2's switch to its own host is left out.

### From Tequila
Ported from [Tequila](https://github.com/recompdev/tequila) (GPL-3.0-or-later) by recompdev, adapted to this tree. Played for about 20 minutes on Linux with an RTX 3060.
- A freeze where the game leaves one of its own task locks taken: the lock is given back (`LARP_NODE_LOCK_PAIR=0` turns this off), and a lock nobody gives back for 15 s is named in the log, with every thread's stack, and handed on (`LARP_NODE_WAIT_S`, `0` turns it off).
- Tree quality above the game's own no longer makes trees vanish, so a high Trees or Distant stand-ins setting chosen before the start now applies (based on larp-more-better v0.8.1).
- Series S: the game's own texture sharpening is left out under DLSS, FSR and XeSS, where it shows as stripes and dots that change every frame (`LARP_TITLE_MIP_BIAS=1` keeps it).
- Weather that stays stuck after a mission or a script: the weather fix is brought up to date (based on larp-more-better v0.7.0, weather fix by sov87). It is still off by default.
- Optional: `LARP_CARD_AWAKE=1` keeps the graphics card's clocks up behind the pause menu and on black screens, against slow first frames after them. Off by default; not yet tried under Proton.

### Other changes
- The Benchmark downloads VIrage v0.7.3 from VIrage's own release on GitHub, pinned to the SHA-256 in its SHA256SUMS. VODKA's hosts and its source-built 0.7.3.post1 package are gone. The first run downloads VIrage again.
- When the game stops drawing frames for good, the thread stacks the stall watchdog prints now also go to `last-run.log`. Before, they went only to stderr, which some Proton builds lose (#14).

## 1.2.0 - VODKA v0.9.1 base

smirnoff-vICE now builds on VODKA v0.9.1. Our own changes stay on top, as in 1.1.0.

**Upgrade from 1.1.0.** Keep the shader cache: v0.9.1 changes no verified shader translation on NVIDIA. Six replacement shaders change and rebuild in seconds. Replace `svice.exe` and `shader-replace/` together.

### From VODKA v0.9.1
- Faster texture streaming while driving: realtime queues drain in order and urgent reads are served first (`LARP_DSTORAGE_BARRIER_PRIO=0` and `LARP_DSTORAGE_SHIELD=0` turn this off).
- Low-RAM protection returns unused streaming buffers and pauses budget growth when the PC runs short of memory.
- Raw reflections for DLSS Ray Reconstruction, off by default, and better Ray Reconstruction guides on water and wet roads.
- Fixes for rings on concrete roads under headlights and dark 8x8 tiles in local shadows.
- The saved object draw distance applies again after the world loads.
- Upgraded PS5 Pro preset, Radeon shader fixes and an optional Series X ultrawide interface plane (`LARP_UW_MAP=plane`).
- Saves can be found in other installations and used in place; save backups are never deleted. This replaces the backup cleanup brought in for 1.1.0 (VODKA #5289).
- Optional steadier sound, a remembered performance overlay mode (Off, Simple or Full) and configurable settings menu and first-person keys.
- Two script faults in story missions no longer end the game (`LARP_SCRIPT_GUARD=0` turns the recovery off), and crash reports tell the original fault from the crash reporter.

### Kept from smirnoff-vICE on the new base
- The updater still uses only this project's GitHub releases; VODKA's new release host is not added to it.
- The Benchmark downloads VIrage from VODKA's release host at git.vodka.build, because VODKA's GitHub repository is gone. The SHA-256 check is unchanged.
- The card memory switches for 12 GB cards, frame-rate caps, held title settings, Discord Rich Presence and the other changes listed under 1.1.0 are unchanged.

## 1.1.0 - VODKA v0.9.0 base and later VODKA fixes

smirnoff-vICE now builds on VODKA v0.9.0 instead of v0.8.1. Our own changes stay on top: the NVIDIA on Proton fixes, the 12 GB VRAM switches, frame-rate caps, held title settings, Discord Rich Presence and the GitHub-only updater.

**Upgrade from 1.0.0.** The shader cache is rebuilt once: the translator and the shader pack change. Settings, saves and the prefix stay as they are. Replace `svice.exe` and `shader-replace/` together: v0.9.0 shaders use a 9-bit lighting-tile layout that older packs lack.

### From VODKA v0.9.0
- Smooth frame pacing on by default, switchable in F10 under Smoothness and response.
- The plain-zlib disk store that caused freezes of several seconds while driving stays off (VODKA #4993).
- Texture sharpness with upscaling, 16x anisotropic filtering on by default and an opt-in for full-detail reflections.
- Ray Reconstruction guided by the water surface, a DLSS model chosen by card, and the INT8 suggestion for RTX 20 and 30 cards.
- Night fixes for building glass, distant windows, clothing, hair and headlights; Rain Fix on by default in free roam.
- Mouse look recovers after an overlay takes the mouse (VODKA #4069), and a bad `bindings.ini` line no longer turns keyboard and mouse off (VODKA #5182).
- A Benchmark page in the launcher, more output resolutions and recovery of saves stored under the wrong ID.

### VODKA pull requests after v0.9.0
- Count the card memory DXGI leaves out of its figures, on native NVIDIA drivers (VODKA #5313, by o-raskin).
- Wake upload waiters when space returns, recheck texture space after an arena failure, and count cap evictions once per trim (VODKA #5365, #5377, #5337, by Ibn-batutta).
- Reject stale ray tracing returns after a pool drain (VODKA #5308, by Ibn-batutta).
- Keep the last good save when an older-format manifest is truncated, keep launcher profiles and paths after a startup read error, and keep the last usable story backup during cleanup (VODKA #5297, #5293, #5289, by rdj415).
- Fix seven v0.9.0 tests that failed on GitHub's runners (VODKA #5307, by harkis123).

### Kept from smirnoff-vICE on the new base
- Where v0.9.0 has a later form of a pull request brought in for 1.0.0 (#3844, #4381, #4746, #4748, #4584, #4684, #4803 and others), that form replaces ours.
- `LARP_ALIAS_FIX`, `LARP_TIGHT_RESERVE`, `LARP_KEPT_TRIM_LARGEST`, the 12 GiB alias-pool sharing threshold and the 8-frame card-pressure raise stay. The translator thread priorities from #4638 are gone: v0.9.0 rebuilt the submit path.
- DLSS Super Resolution stays resident by default (VODKA #4412), which v0.9.0 does not have.
- Frame-rate caps, held title settings, shadow pipeline waits, the material mask decode, number-pad keys, flight prompts, Skip intro videos, the NVIDIA shader cache guard and Discord Rich Presence are unchanged.
- The Benchmark page downloads VODKA's VIrage package from VODKA's v0.9.0 release, checked by SHA-256.
- Runtime and launcher messages name `svice.exe`; the Linux shader preparation summary is found again in the `svice` log.

## 1.0.0 - First release: NVIDIA on Proton fixes, 12 GB VRAM tuning and Discord Rich Presence

The first release of smirnoff-vICE, on VODKA v0.8.1. Earlier development builds called themselves 0.9.0.

**Upgrade from VODKA v0.8.1.** The shader cache is rebuilt once on the first launch: two shader translator fixes change its key. Settings, saves and the prefix stay as they are.

### NVIDIA on Linux (Proton)
- End the title with `ExitProcess` under Wine, so the NVIDIA driver commits its shader disk cache instead of rebuilding about 7,000 pipelines on every launch (VODKA #3844, by HombaGay420).
- Raise NVIDIA's shader heap to 2 GiB under Proton through `DXVK_NVAPI_DRS_SETTINGS=0x1ABC0F=0x80000000`, since NVAPI's DRS database is not available there (VODKA #2769, by eth0ws).
- Port LarpCity's Linux GPU defaults to `linux/run.sh`: NVIDIA NVAPI, device filters, an isolated NVIDIA shader disk cache and Proton vkd3d checks (VODKA #3952, by MarcosRiper).
- Do not blank the screen while playing (VODKA #3724, by ripsnortntear), and ask the desktop not to lock it while Play runs (VODKA #3205, by Hinterhaeltiger).
- Fill the monitor with `linux/fullscreen.py` so a desktop panel leaves no borders (VODKA #4257, by felipe222); Wine's console window is left alone, so it can still be minimised.
- Add a Native Wayland option for Proton (VODKA #4239, by notanhour) and an opt-in to play through Gamescope (VODKA #3420, by hodenbaer).
- Check memory, swap, `vm.max_map_count` and the open-file limit more strictly, and raise the soft open-file limit in `linux/run.sh` (VODKA #3944, by MarcosRiper).
- Recover truncated exit codes and keep Proton's `last-run.log` and crash records in Linux diagnostics (VODKA #4122, by MarcosRiper), and recover the shader preparation summary from `LARP_LOG_FILE` (VODKA #4584, by openmubr).
- Add `LARP_GL_CACHE_GUARD=1`: `linux/run.sh` keeps a copy of the NVIDIA shader cache after each clean run and puts it back after a crash, so one crash no longer costs minutes of recompiling (VODKA #4741, by JoaoPauluu).
- Report the NVIDIA driver version in the launcher's System page.
- Do not stop the game when Proton's `ws2_32.dll` lacks `GetAddrInfoExA` or `WSAConnectByList`. Both calls now return `WSAEOPNOTSUPP` (adapted from VIne-xmem, by Tim van Oudheusden).

### VRAM on 12 GB cards
- Add `LARP_TIGHT_RESERVE=1`: on cards with a budget of 12 GiB or less, the streamed-texture reserve is an eighth of the budget (768 MB to 2 GB) instead of a sixteenth (adapted from larp-gtx-edition, by Ozan Balci).
- Add `LARP_KEPT_TRIM_LARGEST=1`: when kept textures must give memory back, the largest of the 32 oldest leaves first, so fewer textures are streamed back in (adapted from larp-gtx-edition, by Ozan Balci).
- Recheck the kept-texture limit after a budget refresh in the same frame (VODKA #4381, by justlacia).
- Keep DLSS Super Resolution resident by default instead of re-creating it on a Ray Reconstruction fallback, which froze smaller cards for seconds; `LARP_DLSS_KEEP_SR=auto` restores the 0.8.0 behaviour (VODKA #4412, by ESPNex).
- Tune card memory for 12 GB cards (alias-pool sharing up to 12 GiB, a faster reaction to pressure) and the translator thread priorities, which fixes stutter late in a session; `LARP_ALIAS_FIX=1` also keeps depth pages apart in the tiled alias pool (VODKA #4638, by JD-Espinoza).
- React to card pressure after 8 frames again instead of 30, as in the reviewed split of #4638, so a fresh allocation refusal is answered quickly (VODKA #4835, by JD-Espinoza).
- In the tiled alias pool, resolve incompatible HDR pairs largest first, so one conflict no longer detaches smaller compatible textures in a chain (VODKA #4803, by yadavsachinX).
- An overflowing `LARP_KEPT_MIPS_MB` falls back to automatic sizing instead of a tiny cap (VODKA #4689, by justlacia).
- Both new variables are off unless set and leave the pipeline cache as it is.

### Controls
- Switch automatic prompts to key caps only on a new key press, so a held key no longer flips them (VODKA #2680, by HombaGay420).
- Keep the last good on-foot pad layout instead of falling back to Classic, so prompts and keys no longer flip between the Standard and Classic layouts (VODKA #2522, by troyhayes).
- Show the flight keys in pilot prompts: W/S throttle, Shift/Ctrl pitch, Q/E yaw, G landing gear (VODKA #3940, by rinsrevenge).
- Keep a key for pad X at the wheel when Space is the handbrake (VODKA #2868, by 60un), and draw a mouse icon for prompts on mouse buttons (VODKA #4460, by AAsobu).
- Add `LARP_RAW_PAD_KEYS=1`: with Num Lock on, number-pad keys press controller buttons (Num2 A, Num6 B, Num4 X, Num8 Y, Num5 D-pad right, Num7/Num9 LB/RB) for story prompts that ignore every other key (VODKA #3782, by sanleesam).
- Changing or resetting one key in F10 no longer flips the inferred pad layout of an older `bindings.ini`, so Shift stops jumping on Standard (VODKA #4716, by rdj415); a remapped key without its own icon keeps the pad picture instead of showing one key for two actions (VODKA #4704, by rdj415).

### Discord
- Discord Rich Presence, on by default and turned off in the launcher's Game tab or with `LARP_DISCORD=0`: the game's name with the session time, what the player is doing (on foot, the car by its in-game name, flying, a cutscene, the menus), the character, the frame rate and a Download button to this repository (VODKA #3994, by Davery239; the launcher switch after VODKA #867, by mrsevillator). Three more switches, or `LARP_DISCORD_HIDE`, leave out the activity, the character or the frame rate. On Linux, `linux/discord_presence.py` passes it on to the desktop Discord client, since Proton does not connect the game's pipe to it.

### Security
- Update the launcher's `zip` crate from 4.6 to 9.10, which fixes three advisories in ZIP parsing: entries whose two headers disagree (critical), unbounded symlink targets and AES entries cut short. The launcher reads ZIP archives for updates and runtimes.

- The launcher checks for and downloads updates from GitHub only. VODKA's fallback mirror pointed at a git.gtahub.st account this project does not own, so anyone registering that name could have offered the launcher an update.

### Picture and settings
- Hold the title settings that break the picture: sun RT shadows at Low (hair glowed in sunlight), and tree, imposter, thin-surface light and RT local shadow quality at the title's own value. Tree tessellation stays off unless set, since it made trees flicker and cost GPU time. `LARP_ULTRA_HOLDS=0` lifts every hold, and each has its own switch (VODKA #4594, by VGLALALA).
- Give strand hair the sun's tiled shadows at `rt_local_shadows` Low, so hair lit from behind no longer glows (VODKA #4595, by VGLALALA).
- `LARP_UPSCALER_SCALE` also takes the mode words (`quality`, `balanced`, `performance` and the rest), not only a number (VODKA #4642, by tckqt, after hajrs).
- Frame-rate caps from 20 to 60 FPS in steps of 5 in F10 and the launcher, so 25, 35, 45, 50 and 55 are new (VODKA #4813, by VGLALALA, after whisper612, and VODKA #4747, by HombaGay420).
- A frame-rate cap other than 60 (such as 30, 36 or 45) holds when the title asks for 60 Hz at boot or after a display change, and a 25 cap holds when it asks for 30 Hz (VODKA #4953, by Spencer0187, and #4992, by Ibn-batutta).
- **Skip intro videos** also skips the Bink intro movie (VODKA #4673, by VGLALALA).

### Shaders
- Comparison samplers replace their reduction type instead of OR-ing it, so a minimum-reduction shadow sampler no longer becomes a maximum one (VODKA #4573, by VGLALALA).
- Mesh programs whose loop reaches the iteration limit leave through the loop's own exit, so they no longer skip `SetMeshOutputCounts` and hang the GPU (VODKA #4534, by Bungeetaco).
- Decode the G-buffer specular in the material mask replacement as the title does (VODKA #4684, by fromthemoonx).
- Draws in shadow cascades wait for their pipeline instead of being skipped while it compiles, so far shadows are no longer missing after a shader rebuild (VODKA #4661, by VGLALALA).

### Fixes
- Crash records from several threads no longer interleave in `crashes.log` (VODKA #4641, by tckqt, after HombaGay420).
- The launcher no longer says Ready to play when the game file check fails (VODKA #4729, by hodenbaer).
- Split barriers are kept with `LARP_BARRIER_MERGE=0` (VODKA #4719, by manustik), and pipeline lists saved with a UTF-8 signature keep their first entry (VODKA #4686, by justlacia).
- F10 changes made under Default are kept when switching to or exporting another profile, and "Shaders ready" refers to the console each preparation mode prepared (VODKA #4746 and #4748, by Mattouriste).
- Toggling `LARP_SL_BUFFERS`, `LARP_COALESCE_SENDS`, `LARP_DROP_UNBUILT_RT`, `LARP_TURN_LIMIT` or `LARP_GL_CACHE_GUARD` no longer makes the next start prepare pipelines from scratch (VODKA #4759, by notgoodatstocks).
- Turning on the D3D12 debug layer, GPU-based validation or DRED no longer makes the next start prepare pipelines from scratch (VODKA #4914, by SenfsSaat).
- Vertex and sparse buffer ranges are summed without overflowing, and a DRED page fault cut to 48 bits is reported as its sign-extended address (VODKA #4760, #4762 and #4764, by notgoodatstocks).
- Two CI checks inherited from VODKA pass again: release evidence with short Windows temp paths (VODKA #4730) and ShellCheck on the Linux launcher test (VODKA #3307), both by hodenbaer.

### Project
- The files are renamed: the runtime is `svice.exe`, the launcher `svice-launcher` (`svice-launcher.exe` on Windows), and the packages `svice-win64.zip` and `svice-linux-x86_64.tar.gz`, whose top folder is `svice/`. On Linux, settings, saves, the prefix and caches go in `svice` folders (`~/.config/svice`, `~/.local/share/svice`, `~/.cache/svice`); while those do not exist, existing `vodka` folders keep being used, so nothing has to be moved.
- The launcher is now smirnoff-vICE: its own app identifier, window title, release checks against this repository and a Ko-fi link to ko-fi.com/ayozetr. Settings and saves from a previous VODKA install on Linux are still found and imported.
- The NVIDIA Reflex 2 Frame Warp runtime (`nvngx_latewarp.dll` 310.7, NVIDIA-signed, same SHA-256) is served from this repository's `latewarp-310.7` release.
- The F9 and F10 panels, the shader progress notice, the game window's title, the startup errors and the desktop shortcut say smirnoff-vICE, in its colours, with an "S" mark until the project has a logo.
- Shader packs are built in CI with the pinned DXC 1.8.2502.11 (VODKA #4070, by hodenbaer); `main` and every working branch are built and packaged as run artifacts.
- New README, changelog, contributing guide, issue forms and [docs/UPSTREAM.md](UPSTREAM.md), which lists the upstream work brought in and left out.

## 0.8.1 - Initial import of VODKA v0.8.1

The starting point of smirnoff-vICE: the source of VODKA v0.8.1 (commit `da4549a`), unchanged. VODKA is a GPL-3.0-or-later fork of larp, an Xbox Series compatibility layer for Windows x64 that also runs on Linux through Proton. Its history up to this version stays with the VODKA project.
