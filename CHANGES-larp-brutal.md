# larp-brutal changes

Base: larp-more-better v0.6.2 (source a712fff), commit 24c51bc in this repository.
Ported pieces name the VODKA commit they come from.

## brutal-0.1.3
- Frame generation on an RTX 40 with the built-in MFG unlock always runs on larp's own NGX path (Streamline is not
  loaded there), so 2x to 6x change from F10 while playing, as in VODKA. 0.1.2 picked that path only when started
  at 3x or more; started at 2x it stayed on Streamline, which cannot go past 2x on these cards.
- F10 checked row by row, by keys and by clicks, in the game and in tests; what did not change now does:
  - Clicks: the quick panel read the mouse button by its state, so a click could be missed or, with the window's
    own messages, counted twice; its clicks now come from the window's button messages, once each and in order.
  - Start options the launcher sets (DLSS Preset, Streamline Frame Gen, RT denoiser tuning, HDR Output, Button
    Prompts) were locked in F10 when the game started from the launcher, so a change there did nothing. F10 now
    reads and writes them in the launcher's options.ini (a tool's run: its own copy), so both show the same and
    the next start takes F10's choice; only a variable env.ini sets stays fixed.
    Checked both ways with the launcher: options picked there show in F10 and reach the game; F10's choices show
    in the launcher when it is opened again and are taken at the next start.
  - RT denoiser tuning in F10 has the launcher's Raw and RR too, so every launcher choice shows as it is.
  - DLSS Preset had nothing behind it (every change failed). It is now LARP_DLSS_PRESET at the next start:
    Default (M), J, K, L, M.
  - Each change F10 makes is logged as the full menu's are (`settings overlay: <row> -> <value>`), and the quick
    panel's opening and closing.
- Perf HUD: while frame generation makes frames, the title's own frame rate beside the shown one:
  "146 FPS (base 50) · 6.9 ms" (compact and the bar), "(base 50)" beside the big number (expanded). The
  base is the title's frames frame generation counted each half second (larp's and Skodar's), the shown
  rate over the factor elsewhere; nothing is added with frame generation off or paused.
- HDR: larp never switches Windows HDR any more. It switched it on for the game and off after (the launcher's
  "Windows HDR for the game", on by default), which changed it for other games too, and a game that did not end
  cleanly left it on. HDR10 output is now offered only while Windows HDR is on for the game's monitor:
  - F10: HDR Output greyed at Off, "Turn on Windows HDR to enable" under it and what to do in its card
    (Win+Alt+B); read again each time F10 opens. A monitor without HDR says so.
  - Launcher: HDR10 output greyed at Off with the same note, the setup wizard's "On: HDR10" too; read again every
    2 s, so turning Windows HDR on or off with the launcher open shows at once.
  - With Windows HDR off the game runs in SDR and its log says why. The "Windows HDR for the game" option is gone
    (an options.ini that has it is read as before, the line passed over).
- Panel colour Black was kept only until the game closed: the next start showed the classic grey again.
- The classic menus are gone: the full menu's "Menu style: classic" (the old text panel, which could not be left)
  and "In-game menu style: Classic full menu" (F10 opening the full menu). F10 opens the quick panel; Shift+F10
  or its "Full menu" button the full menu, always in its new look. A saved classic style is not taken.

## brutal-0.1.2
- Frame generation 3x to 6x on RTX 40: Streamline holds these cards to 2x whatever the built-in MFG unlocker
  patched (`numFramesToGenerateMax (1)`), so started at 3x or more on an RTX 40 with the built-in unlocker, frame
  generation runs on larp's own NGX path, which reaches 6x. Measured at 4x on an RTX 4090 (4K, DLSS Performance):
  about 190 presents a second from about 48 of the title's frames. A change from 2x to 3x+ in F10 takes the
  next start. The periodic present line in the log now gives frame generation's presents, title frames and
  generated frames a second.
- Perf HUD Size (F10 > Controls & HUD, 50% to 100%): the perf HUD (F9) drawn smaller from its corner.
- The expanded perf HUD shows the output size, the render size and the scale between them.

## brutal-0.1.1
- Look: the classic Windows (9x) look across larp-brutal, plain and square, nothing animated.
  - Launcher: grey dialog faces, Microsoft Sans Serif, sunken white fields, raised buttons, a navy selected tab,
    etched group frames round each section, the system title bar (no visual styles, no dark theme).
  - Shader build screen: one classic dialog (navy title bar, the count, a block progress bar, the percentage) in
    place of the slides; no pictures, no rotation.
  - In-game quick panel (F10): a solid grey window with a raised edge and a navy title bar, square controls,
    black text, a white sunken help box; the HUD (F9) and toasts the same. Windows' own Microsoft Sans Serif and
    Arial Bold where Windows has them (Inter otherwise). "Reduce Motion" is on by default, so the panel does not
    slide or ease.
  - Classic full menu and performance panels: grey with a raised 3-D edge, a navy-to-blue title band, etched
    rules, dark text. Panel colour "classic" (the new default) also gives the small FPS panel a grey bevelled face.
- F3 toasts say what happened: "DLSS 5: ON", "DLSS 5: OFF", or why it did not start (files not installed:
  Launcher > Setup > Download DLSS 5; needs the DLSS upscaler; unavailable, F10 shows why). The in-menu status
  for missing or bad DLSS 5 files points to the same launcher button (it named VODKA's "Get Runtimes").

## brutal-0.1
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
