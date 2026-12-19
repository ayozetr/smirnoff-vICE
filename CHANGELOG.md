# Changelog

## 0.9.0 - NVIDIA on Proton fixes, 12 GB VRAM tuning and smirnoff-vICE branding

**Upgrade from v0.8.1.** Keep your shader cache: no shader translator source changed.

### NVIDIA on Linux (Proton)
- End the title with `ExitProcess` under Wine, so the NVIDIA driver commits its shader disk cache instead of rebuilding about 7,000 pipelines on every launch (VODKA #3844, by HombaGay420).
- Raise NVIDIA's shader heap to 2 GiB under Proton through `DXVK_NVAPI_DRS_SETTINGS=0x1ABC0F=0x80000000`, since NVAPI's DRS database is not available there (VODKA #2769, by eth0ws).
- Port LarpCity's Linux GPU defaults to `linux/run.sh`: NVIDIA NVAPI, device filters, an isolated NVIDIA shader disk cache and Proton vkd3d checks (VODKA #3952, by MarcosRiper).
- Do not stop the game when Proton's `ws2_32.dll` lacks `GetAddrInfoExA` or `WSAConnectByList`. Both calls now return `WSAEOPNOTSUPP` (adapted from VIne-xmem, by Tim van Oudheusden).

### VRAM on 12 GB cards
- Add `LARP_TIGHT_RESERVE=1`: on cards with a budget of 12 GiB or less, the streamed-texture reserve is an eighth of the budget (768 MB to 2 GB) instead of a sixteenth (adapted from larp-gtx-edition, by Ozan Balci).
- Add `LARP_KEPT_TRIM_LARGEST=1`: when kept textures must give memory back, the largest of the 32 oldest leaves first, so fewer textures are streamed back in (adapted from larp-gtx-edition, by Ozan Balci).
- Recheck the kept-texture limit after a budget refresh in the same frame (VODKA #4381, by justlacia).
- Both new variables are off unless set and leave the pipeline cache as it is.

### Controls
- Switch automatic prompts to key caps only on a new key press, so a held key no longer flips them (VODKA #2680, by HombaGay420).

### Project
- The launcher is now smirnoff-vICE: its own app identifier, window title, release checks against this repository and a Ko-fi link to ko-fi.com/ayozetr. Settings and saves from a previous VODKA install on Linux are still found and imported.
- The NVIDIA Reflex 2 Frame Warp runtime (`nvngx_latewarp.dll` 310.7, NVIDIA-signed, same SHA-256) is served from this repository's `latewarp-310.7` release.
- New README, changelog and issue forms.

## 0.8.1 - Initial import of VODKA v0.8.1

The starting point of smirnoff-vICE: the source of VODKA v0.8.1 (commit `da4549a`), unchanged. VODKA is a GPL-3.0-or-later fork of larp, an Xbox Series compatibility layer for Windows x64 that also runs on Linux through Proton. Its history up to this version stays with the VODKA project.
