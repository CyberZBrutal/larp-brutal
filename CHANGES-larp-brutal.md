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
