# Upstream work in smirnoff-vICE

smirnoff-vICE started from VODKA v0.8.1 (commit `da4549a`), itself a fork of larp, moved to VODKA v0.9.0 (tag `v0.9.0`) for 1.1.0, to VODKA v0.9.1 (tag `v0.9.1`) for 1.2.0, and to VODKA v0.9.2 (tag `v0.9.2`) after that. VODKA's own repositories are gone (GitHub, then git.vodka.build and git.gtahub.st/skuza/vodka, all by late December 2026). Its history, tags and later community fixes live on in Vodka Continued (https://git.gtahub.st/ClemEsBot1/vodka-continued), which does not carry the older pull requests. Most pull requests in the table below are part of v0.9.0 now; where v0.9.0 has a later form of a change, that form is the one kept. Fixes from VODKA's open pull requests and from other GPL-3.0 forks are brought in one topic at a time, each with credit in its commit, in [CHANGELOG.md](CHANGELOG.md) and in the README.

## Brought in

| Source | Author | What it does |
|---|---|---|
| Vodka Continued (after v0.9.2) | ClemEsBot1 and contributors | Engine fixes (about 140 commits), launcher fixes (32) and c0ldpiston's FSR 3.1 frame generation fixes; each commit message lists every change with its author and Vodka Continued commit |
| Tequila 41e52f4, 5dcf377 | recompdev | Gives back a task lock the title leaves taken, and ends a freeze on a lock nobody gives back |
| Tequila 827e112 | recompdev (after larp-more-better) | Tree quality above the title's own without trees vanishing (the draw distance part was already in v0.9.1) |
| Tequila e314476 | recompdev | Series S's hand sharpening left out under DLSS, FSR and XeSS |
| Tequila accf510 | recompdev | Card kept awake behind menus and black screens, opt-in here |
| Tequila be81e62, c9927c7 | recompdev (after larp-more-better, sov87) | Newer weather fix, still off by default |
| Tequila 667af495, 6b3ef414, 6da42077, 824a0367, c74f0b07, 0b697e27, 3b505834 | recompdev (after larp-more-better, VODKA, Darner) | Offline achievements, off by default: the game's own count, a local store, a notice and the launcher's Achievements page; the notice, its chime and the page are redrawn in this project's style, and Tequila's native renderer parts are left out |
| VODKA #3844 | HombaGay420 | Ends the title with `ExitProcess` under Wine so the NVIDIA driver keeps its shader disk cache |
| VODKA #2769 | eth0ws | 2 GiB NVIDIA shader heap under Proton through `DXVK_NVAPI_DRS_SETTINGS` |
| VODKA #2680 | HombaGay420 | A held key no longer flips automatic prompts to key caps |
| VODKA #3952 | MarcosRiper | LarpCity's Linux GPU environment defaults and Proton vkd3d checks |
| VODKA #4381 | justlacia | Rechecks the kept-texture limit after a same-frame budget refresh |
| VODKA #3724 | ripsnortntear | The screen does not blank while playing |
| VODKA #4239 | notanhour | Native Wayland option for Proton |
| VODKA #3420 | hodenbaer | Opt-in Gamescope for Play |
| VODKA #3944 | MarcosRiper | Stricter memory and open-file limit checks on Linux |
| VODKA #4257 | felipe222 | `linux/fullscreen.py` fills the monitor (Wine's console window is left alone here) |
| VODKA #3205 | Hinterhaeltiger | The desktop does not lock the screen while Play runs |
| VODKA #4122 | MarcosRiper | Truncated exit codes and Proton crash records in Linux diagnostics |
| VODKA #4070 | hodenbaer | Pinned DXC for the shader pack in CI |
| VODKA #2522 | troyhayes | Keeps the last good on-foot pad layout, so prompts and keys stop flipping between Standard and Classic |
| VODKA #3940 | rinsrevenge | Flight key caps in pilot prompts |
| VODKA #2868 | 60un | A key for pad X at the wheel when Space is the handbrake |
| VODKA #4460 | AAsobu | Mouse icon for prompts on mouse buttons |
| VODKA #3782 | sanleesam | Opt-in `LARP_RAW_PAD_KEYS=1`: number-pad keys press controller buttons |
| VODKA #4412 | ESPNex | DLSS Super Resolution stays resident by default |
| VODKA #4584 | openmubr | Linux shader preparation summary recovered from `LARP_LOG_FILE` |
| VODKA #4573 | VGLALALA | Comparison samplers keep their reduction type (shadow filtering) |
| VODKA #4534 | Bungeetaco | Mesh loops at the iteration limit no longer hang the GPU |
| VODKA #4642 | tckqt (after hajrs, #1271) | `LARP_UPSCALER_SCALE` takes the mode words too |
| VODKA #4594, #4595 | VGLALALA | Holds the title settings that break the picture; tree tessellation off unless set; sun shadows for strand hair |
| VODKA #4661 | VGLALALA | Shadow draws wait for their pipeline instead of being skipped |
| VODKA #4638 | JD-Espinoza | Late-session stutter on 12 GB cards; `LARP_ALIAS_FIX` |
| VODKA #4716, #4704 | rdj415 | F10 rebinds keep the pad layout; prompt icons for remapped keys |
| VODKA #4684 | fromthemoonx | Material mask specular decoded as the title does |
| VODKA #4673 | VGLALALA | Skip intro videos also skips the Bink intro |
| VODKA #4741 | JoaoPauluu | Opt-in `LARP_GL_CACHE_GUARD=1`: NVIDIA shader cache snapshot around unclean exits |
| VODKA #4730, #3307 | hodenbaer | Two inherited CI failures |
| VODKA #4719, #4686, #4689, #4641, #4729 | manustik, justlacia, tckqt (after HombaGay420), hodenbaer | Small runtime and launcher fixes |
| VODKA #4803 | yadavsachinX | Tiled alias pool conflicts resolved largest first, so one HDR conflict no longer detaches smaller compatible textures in a chain |
| VODKA #4835 | JD-Espinoza | Card-pressure raise back to 8 frames, as in the reviewed split of #4638 |
| VODKA #4759, #4760, #4762, #4764 | notgoodatstocks | Four runtime-only switches keep the warm manifest; overflow-safe vertex and sparse ranges; 48-bit DRED page faults read as sign-extended |
| VODKA #4746, #4748 | Mattouriste | F10 changes under Default survive profile switches and exports; "Shaders ready" follows the console each mode prepared |
| VODKA #4813, #4747 | VGLALALA (after whisper612), HombaGay420 | Frame-rate caps from 20 to 60 in steps of 5 |
| VODKA #3994, #867 | Davery239, mrsevillator | Discord Rich Presence from the game, turned on by the launcher's switch; passed on to Discord on Linux by `linux/discord_presence.py` |
| VODKA #4953, #4992 | Spencer0187, Ibn-batutta | A configured frame-rate cap other than 60 holds when the title asks for 60 Hz, and 25 holds when it asks for 30 Hz |
| VODKA #4914 | SenfsSaat | The D3D12 debug layer, GPU-based validation and DRED switches keep the warm manifest |
| VODKA #5313, #5365, #5377, #5308, #5337 | o-raskin, Ibn-batutta | Card memory DXGI leaves out (native NVIDIA only), upload waiters woken when space returns, texture space rechecked after an arena failure, stale ray tracing returns rejected after a pool drain, cap evictions counted once |
| VODKA #5297, #5293, #5289 | rdj415 | The last good save survives a truncated manifest; a startup read error no longer wipes launcher profiles; cleanup keeps the last usable story backup (replaced in v0.9.1, which never deletes save backups) |
| VODKA #5307 | harkis123 | Seven v0.9.0 tests that failed on GitHub's runners |
| larp-gtx-edition `1d37057`, `532e234` | Ozan Balci | `LARP_TIGHT_RESERVE` and `LARP_KEPT_TRIM_LARGEST` |
| VIne-xmem `b8d4653` | Tim van Oudheusden | Fallback when Wine lacks `GetAddrInfoExA` |

## Left out, and why

| Source | Reason |
|---|---|
| Vodka Continued: updater, crash report relay, Quit Game, Sunset look and names, smoothed lamp shadows, 60 FPS default, nitro key, overlay position | Its own identity and services, Windows-only add-ons, or new defaults that change how the game looks |
| Tequila c877cad, b9154cb | The broken-texel fill before DLSS sits on a cleaning stage of about 850 lines this tree does not have |
| Tequila 7211fc1 | A shader translator change found in the code, not in the game; it would rebuild every shader |
| Tequila hand-written shaders | Sun shadow, painted-over layers and about 150 performance shaders: written for Tequila's shader interface files, and several replace programs this tree does not have |
| Tequila 6d22205, 47b5220 | Super Resolution already keeps preset K on RTX 20 and 30 here, and v0.9.2 brings its own Ray Reconstruction preset choice |
| Tequila 8857803 | HDR fallback already in v0.9.1 |
| VODKA #4378 | Rewrites the same trim function as #4381 |
| VODKA #4486 | Rewrites the prompt icon generation that #3940 also changes; needs a manual merge and a playtest |
| VODKA #1033 | Out of date; #2868 covers the same case |
| VODKA #4580, #4497, #4554 | Conflict with this tree and help little on NVIDIA (motion blur with frame generation, F8 camera, an opt-in Wine alias) |
| VODKA #4611 | Conflicts with #4638, which already moves the alias-pool sharing threshold to 12 GiB |
| VODKA #4476 | The reviewer asked for changes |
| VODKA #4713, #4615, #4608, #4617 | Prefer GE-Proton over Experimental; tune the Series X profile; WDDM paging on Windows; card memory on AMD |
| VODKA #4727, #4666, #4631 | A 5,600-line CPU-side rework (the test machine is GPU-bound); first person and a keyboard gas ramp, larger features to look at later |
| VODKA #4853 | Changes the shader translator for two hair shadow shaders (only with ray-traced local shadows at Medium) and has no review yet |
| VODKA #4800, #4796, #4834 | Stalls measured in the Windows driver's paging and NVIDIA's DXCache on Windows; card budgets for 8 GB cards and 16 GB hosts |
| VODKA #4836, #4638 (split) | Already here from the combined #4638 |
| VODKA #4775, #4782, #4761, #4763 | The reviewer asked for changes |
| VODKA #4783, #4802, #4801, #4854 | DLSS 5 neural rendering, Multi Frame Generation and HDR with DLSS 5: not used on an RTX 3060 |
| VODKA #4809 to #4833 (VGLALALA's launcher batch), #4786, #4850 | Large launcher features without review, several for Windows only (Defender, Adrenalin, Zen 5) |
| VODKA #4880, #4881, #4875 | Save retries, a free-space check before saving and the end-of-title cleanup deadline: the reviewer found delays that can outlast the shutdown grace and a spawn that can panic, too risky for saves |
| VODKA #4884 | Shows the real NVIDIA vendor when dxvk-nvapi is off; `linux/run.sh` turns dxvk-nvapi on, and the test machine already reports `vendor=Nvidia` |
| VODKA #5277 | Changes when FSR frame generation pauses and resumes, on by default; the reviewer found frames that toggle generation, generation starting on loading screens and sleeps of up to 125 ms, still unanswered |
| VODKA #5057 | Keeps the warm manifest with three overlay switches this tree does not have |
| FSR frame generation, Anti-Lag 2 and XeSS pull requests | Aimed at AMD and Intel; NVIDIA cards use DLSS |
| linux-native (Vulkan) | A separate engine, not a patch; about 20 FPS on an RTX 3060 against about 28 here |
| [AmericasLauncher](https://github.com/isaac-btw/AmericasLauncher) and [its Linux edition](https://github.com/isaac-btw/AmericasLauncher-linux) | A Windows launcher (C#) that builds and starts several layers; on Linux it runs under Wine, and its one Linux runner is a script with one person's paths. This project has its own launcher |
| [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo) (foxhound base) | Its speed work targets a CPU-bound PC (an RTX 3090 Ti, where halving the pixels gained nothing); the build settings it found (LTO, one codegen unit, mimalloc, AVX2) are already here. Its Linux notes cover two-minute runs. It ships with the title's ray tracing off and foxhound's ambient stand-in in its place |
| [expVI](https://github.com/ExpBetter/expVI) (victory-corgi for an RTX 3060) | Launcher settings over victory-corgi, measured at about 15 FPS in the open world on an RTX 3060 12 GB, against about 30 here on the same card |
| [foxhound](https://github.com/readmet3xt-lab/foxhound) (VIctory fork for NVIDIA RTX) | Last change 2026-12-03, older than this base. Its measured gains are on the CPU thread that prepares submissions; on the test machine here the GPU is the limit. Its water read-back is already in this tree. Its ambient stand-in is listed below |
| [Leonida](https://github.com/ItsNotRexed/Leonida) (static recompilation) | A separate design: it recompiles the title and translates its RDNA2 shaders to SPIR-V for its own C++ runtime, and the title did not boot yet when it was reviewed. No code applies here; its public repository is no longer available |

## Worth reading again later

- **Leonida's notes** on the story save format (JSAV and ASAV containers) and on mapping a keyboard to pad buttons through GameInput, if the launcher ever converts saves or the prompts need another look. Its notes on audio banks and radio stations cover the game's music.
- **foxhound's ambient stand-in** (`crates/victory-gpu/src/ambient.rs`, after VIctory-Belobug-AMD). With `LARP_RT=off` every ray misses and interiors go dark; foxhound estimates the missing light from the title's own radiance cache right after its diffuse resolve pass. Porting it needs those three passes identified by hash for this build. VIctory-Neo and expVI run with it in place of the title's ray tracing (VIctory-Neo: 26 to 30 FPS at 1440p, Series X profile, on an RTX 5070 12 GB). Worth it only if `LARP_RT=off` gains enough frame rate on the test machine.
- **Licences of other projects for this game.** PercyStar (an RPF9 explorer and RDNA2 disassembler) uses a source-available non-commercial licence, and americas-recomp is GPL-2.0-only. Neither can be combined with GPL-3.0-or-later code: their format observations can be reimplemented from the facts, but no code, comments or tables may be copied.

## How to bring in the next one

1. Fetch the pull request's diff (the pull request's `.diff` from git.gtahub.st) and try `git apply --check` on `linux-prs`.
2. On a conflict, fetch the pull request's head into a temporary ref and apply with `git apply -3`; delete the ref afterwards and never push it.
3. State the shader cache impact: any change under `crates/larp-shader` changes the translator digest and rebuilds every cache once. Keep the hash salts in `shader_cache.rs` as they are. It also leaves the embedded translation manifest (`crates/larp-shader/translation/`) stale: branch builds only warn about it (`-AllowStaleManifest`), but a release must regenerate it from the game's shaders with `svice.exe shader-manifest` first. The VODKA v0.8.1 manifest is stale since #4573 and #4534.
4. One commit per topic, with the author and the pull request number. Add it to the table above and to the changelog.
5. Push `linux-prs`, then rebase `rename-svice` on it. The `Build` workflow packages both.
