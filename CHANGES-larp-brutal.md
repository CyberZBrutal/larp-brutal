# larp-brutal changes

Base: larp-more-better v0.6.2 (source a712fff), commit 24c51bc in this repository.
Ported pieces name the VODKA commit they come from.

## Unreleased
- README: fork notice and credits.
- Crowd and traffic density (`crowd_density`, `traffic_density`, 0% to 150%, live in F10; `LARP_CROWD_DENSITY`, `LARP_TRAFFIC_DENSITY`).
  From VODKA 225e47f (larpcity #2563): detours of the title's five population density getters (build 1.0.2.1).
- Rain Fix (`rain_fix` in F10 / settings.ini; `LARP_RAIN_FIX=1` for the default). From VODKA e8e1a6c and later fixes
  (`apps/larp/src/rain.rs` as of VODKA 2ee84de), originally #1652 by @kGierek, adapted from Enlil / KetcappDev's Larp Universal Rain Fix.
- Simple Ray Reconstruction switch (`ray_reconstruction = on`, `LARP_RR=1`): DLSS (chosen or default) runs as the existing `dlss-rr` upscaler.
- DLSS 5 Neural Rendering (`neural_rendering = on`, `neural_rendering_scale` 100%/75%/50%/25%, live in F10; experimental, off by default).
  From VODKA 24c529a (`crates/larp-gpu/src/dlss/nr*`): originally VODKA #479 by bangforyourbuck-sudo with the design from somacoder (#272),
  based on work by Git-Uzair and morphberry, HDR by Giuseppe Barchetta, resolution scaling by Jx275.
  Runs on the finished picture at present, before frame generation, with the depth and motion vectors frame generation gathers.
  Runtimes are not in this repository: RTX 50 needs NVIDIA's signed `nvngx_dlssnr.dll` in `bin\dlss\`;
  RTX 20/30/40 need the hash-pinned openNR `nvngx_dlssnr.dll` (SHA-256 cdfa6c1e…) in `bin\dlss-nr-compat\` (the same files VODKA's launcher installs).
  Measured on an RTX 4090 / i9-14900K at 4K, DLSS Performance + FG 2x: off 55.4 fps (1% low 49.5); model 50% 49.6 (45.5); model 100% 41.5 (20.7).
- F3 in play switches DLSS 5 Neural Rendering on or off (menu open or not), saved like the F10 row, with a short
  "DLSS 5 Neural Rendering on/off" toast. The launcher lists F3 among larp's own keys.
- Launcher (packaging/frontier-launcher), larp-brutal's own look: graphite, toxic green and hazard amber in place of
  larp-more-better's sunset palette; a new icon ("B" over a hazard stripe), header and window title.
- Launcher: Setup tab "Download DLSS 5 (745 MB)" fetches the pinned archive VODKA's launcher uses
  (ShyVortex/dlss-unlocked NR-v0.10.11, SHA-256 ccdaeed7…), checks it and both DLLs by SHA-256 and puts them in
  bin\dlss (signed, RTX 50) and bin\dlss-nr-compat (openNR, RTX 20/30/40).
- Launcher: the NVIDIA tab's DLSS 5 section now drives the working `neural_rendering` and `neural_rendering_scale`
  (larp-more-better's rows, which its larp.exe never read, are kept hidden for its presets); a Game tab section for
  crowd density, traffic density and the Rain Fix. pt-BR labels for them.
- `larp settings-template` prints the default settings file; bin\settings-template.ini regenerated from it, so the
  launcher lists the new options before the game's first start.
