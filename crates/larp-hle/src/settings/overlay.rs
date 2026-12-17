use larp_game::settings::When;
use larp_ingame_ui::settings::value;
use larp_ingame_ui::{BundleNotice, DisplayInfo, HostError, LockNote, OverlayHost, SettingId, Settings, ToastKind, When as Takes};

use super::{Opt, Pick, State, extra, menu, state};

enum Link {
    Opt { key: &'static str, picks: &'static [&'static str] },
    Kept { key: &'static str, var: Option<&'static str>, values: &'static [&'static str], takes: Takes },
    Upscaler,
    RayReconstruction,
    /// A row with nothing behind it (none now: DLSS Preset is kept for the next start).
    #[allow(dead_code)]
    Unbacked,
}

const UPSCALERS: [&str; 4] = ["dlss", "fsr", "xess", "off"];
const DLSS: &str = "dlss";
const DLSS_RR: &str = "dlss-rr";
const UPSCALER: &str = "upscaler";
const PAD_CHORD: &str = "overlay_pad_chord";

fn link(id: SettingId) -> Link {
    match id {
        SettingId::Upscaler => Link::Upscaler,
        SettingId::RayReconstruction => Link::RayReconstruction,
        SettingId::DlssPreset => Link::Kept {
            key: "dlss_preset",
            var: Some("LARP_DLSS_PRESET"),
            values: &["", "j", "k", "l", "m"],
            takes: Takes::Start,
        },
        SettingId::RrMode => Link::Opt {
            key: "rr_mode",
            picks: &["", "native", "quality", "balanced", "performance", "ultra performance"],
        },
        SettingId::UpscaleQuality => {
            Link::Opt { key: "upscaler_mode", picks: &["performance", "balanced", "quality", "native"] }
        }
        SettingId::FrameGen => {
            Link::Opt { key: "frame_generation", picks: &["off", "2x", "3x", "4x", "5x", "6x"] }
        }
        SettingId::StreamlineFg => Link::Kept {
            key: "fg_backend",
            var: Some("LARP_FG_BACKEND"),
            values: &["", "streamline"],
            takes: Takes::Start,
        },
        SettingId::Reflex => Link::Opt { key: "reflex", picks: &["off", "on", "boost"] },
        SettingId::Refresh => Link::Opt { key: "frame_rate", picks: &["unlimited", "30", "60", "120"] },
        SettingId::TextureDetail => {
            Link::Opt { key: "texture_detail", picks: &["full", "1 level down", "2 levels down"] }
        }
        SettingId::MotionBlur => Link::Opt { key: "motion_blur", picks: &["off", "on"] },
        SettingId::HdrPeak => Link::Opt { key: "hdr_peak_nits", picks: &["400", "600", "800", "1000", "1400"] },
        SettingId::Sharpening => Link::Opt {
            key: "upscaler_sharpening",
            picks: &["off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1"],
        },
        SettingId::RtQuality => {
            Link::Kept { key: "rt_ultra", var: Some("LARP_RT_ULTRA"), values: &["", "crisp", "max", "auto", "raw", "rr"], takes: Takes::Start }
        }
        SettingId::Hdr => Link::Kept { key: "hdr", var: Some("LARP_HDR"), values: &["", "1"], takes: Takes::Start },
        SettingId::Prompts => Link::Kept {
            key: "prompts",
            var: Some("LARP_PROMPTS"),
            values: &["", "xbox", "playstation", "keys"],
            takes: Takes::Start,
        },
        SettingId::PerfHud => {
            Link::Kept { key: "overlay_hud", var: None, values: &["off", "compact", "expanded"], takes: Takes::Now }
        }
        SettingId::ReduceMotion => {
            Link::Kept { key: "overlay_reduce_motion", var: None, values: &["0", ""], takes: Takes::Now }
        }
        SettingId::BootHint => Link::Kept { key: "overlay_hint", var: None, values: &["0", ""], takes: Takes::Now },
        SettingId::HudSize => Link::Kept {
            key: "overlay_hud_size",
            var: None,
            values: &["50", "60", "70", "80", "90", ""],
            takes: Takes::Now,
        },
        SettingId::PadChord => Link::Kept {
            key: PAD_CHORD,
            var: Some("LARP_OVERLAY_PAD_CHORD"),
            values: &["", "1"],
            takes: Takes::Now,
        },
    }
}

fn takes(when: When) -> Takes {
    match when {
        When::Now => Takes::Now,
        When::Reset => Takes::Reset,
        When::Start(_) => Takes::Start,
    }
}

fn opt(s: &State, key: &str) -> Result<usize, HostError> {
    s.opts.iter().position(|o| o.def.key == key).ok_or(HostError::Unavailable)
}

fn pick_of(s: &State, o: usize, text: Option<&str>) -> Result<Pick, HostError> {
    match text {
        None => Ok(None),
        Some(t) => s.opts[o].def.choices.iter().position(|c| c.text == t).map(Some).ok_or(HostError::Unavailable),
    }
}

fn wanted_text(s: &State, o: usize) -> Option<&'static str> {
    let opt = &s.opts[o];
    opt.wanted.map(|i| opt.def.choices[i].text)
}

fn chosen(o: &Opt) -> Option<&str> {
    match &o.env {
        Some((text, number)) => o.def.choices.iter().find(|c| c.value == *number).map_or(Some(text.trim()), |c| Some(c.text)),
        None => o.wanted.map(|i| o.def.choices[i].text),
    }
}

fn effective(o: &Opt) -> Option<&str> {
    chosen(o)
        .or_else(|| o.title.and_then(|v| o.def.choices.iter().find(|c| c.value == v)).map(|c| c.text))
        .or_else(|| o.def.target.layer_default())
}

fn set_pick(s: &mut State, o: usize, text: Option<&str>) -> Result<Takes, HostError> {
    if s.opts[o].env.is_some() {
        return Err(HostError::Rejected);
    }
    let pick = pick_of(s, o, text)?;
    if s.opts[o].wanted == pick {
        return Ok(takes(s.opts[o].when(s.live)));
    }
    Ok(takes(menu::apply_pick(s, o, pick)))
}

fn upscaler_text(s: &State, v: u8) -> Result<&'static str, HostError> {
    let o = opt(s, UPSCALER)?;
    let rr = wanted_text(s, o) == Some(DLSS_RR);
    match UPSCALERS.get(usize::from(v)) {
        Some(&DLSS) if rr => Ok(DLSS_RR),
        Some(t) => Ok(*t),
        None => Err(HostError::Rejected),
    }
}

fn rr_text(s: &State, v: u8) -> Result<Option<&'static str>, HostError> {
    let o = opt(s, UPSCALER)?;
    let now = wanted_text(s, o);
    let dlss = matches!(now, Some(DLSS | DLSS_RR));
    match (v, now) {
        (value::OFF, Some(DLSS_RR)) => Ok(Some(DLSS)),
        (value::OFF, _) => Ok(None),
        (value::ON, None) => Ok(Some(DLSS_RR)),
        (value::ON, _) if dlss => Ok(Some(DLSS_RR)),
        _ => Err(HostError::Rejected),
    }
}

fn apply(s: &mut State, id: SettingId, v: u8) -> Result<Takes, HostError> {
    if lock_note(id).is_some() {
        return Err(HostError::Rejected);
    }
    match link(id) {
        Link::Unbacked => Err(HostError::Unavailable),
        Link::Opt { key, picks } => {
            let o = opt(s, key)?;
            let text = *picks.get(usize::from(v)).ok_or(HostError::Rejected)?;
            set_pick(s, o, Some(text).filter(|t| !t.is_empty()))
        }
        Link::Upscaler => {
            let o = opt(s, UPSCALER)?;
            let text = upscaler_text(s, v)?;
            set_pick(s, o, Some(text))
        }
        Link::RayReconstruction => {
            let o = opt(s, UPSCALER)?;
            match rr_text(s, v)? {
                Some(text) => set_pick(s, o, Some(text)),
                None if s.opts[o].env.is_some() => Err(HostError::Rejected),
                None => Ok(takes(s.opts[o].when(s.live))),
            }
        }
        Link::Kept { var, values, takes, .. } => {
            if var.is_some_and(user_fixed) {
                return Err(HostError::Rejected);
            }
            values.get(usize::from(v)).map(|_| takes).ok_or(HostError::Rejected)
        }
    }
}

fn persist(s: &mut State, id: SettingId, v: u8) -> Result<(), HostError> {
    let o = match link(id) {
        Link::Unbacked => return Err(HostError::Unavailable),
        Link::Kept { key, values, .. } => {
            let kept = values.get(usize::from(v)).ok_or(HostError::Rejected)?;
            menu::write_value(s, key, (!kept.is_empty()).then_some(*kept)).map_err(|_| HostError::Io)?;
            if let (Some(path), Some((option, words))) = (launcher::options_path(), launcher::option(id)) {
                let word = words.get(usize::from(v)).ok_or(HostError::Rejected)?;
                launcher::write(&path, option, word).map_err(|_| HostError::Io)?;
                println!("settings       overlay: {option} = {word} written to {} (the launcher's)", path.display());
            }
            return Ok(());
        }
        Link::Opt { key, .. } => opt(s, key)?,
        Link::Upscaler | Link::RayReconstruction => opt(s, UPSCALER)?,
    };
    menu::persist_pick(s, o).map_err(|_| HostError::Io)
}

fn shown(s: &State, id: SettingId) -> Option<u8> {
    let index = |i: usize| u8::try_from(i).ok();
    // Windows HDR off: the game runs in SDR, whatever the file says.
    if lock_note(id).is_some() {
        return Some(0);
    }
    match link(id) {
        Link::Unbacked => None,
        Link::Opt { key, picks } => {
            let o = &s.opts[opt(s, key).ok()?];
            let text = effective(o).unwrap_or("");
            let unset = chosen(o).is_none() && o.title.is_none();
            picks
                .iter()
                .position(|p| p.eq_ignore_ascii_case(text))
                .or_else(|| picks.iter().position(|p| p.is_empty()).filter(|_| unset))
                .and_then(index)
        }
        Link::Upscaler => {
            let o = opt(s, UPSCALER).ok()?;
            match wanted_text(s, o).filter(|_| s.opts[o].wanted != s.opts[o].running) {
                Some(pending) => upscaler_row(pending),
                None => upscaler_index(larp_gpu::dlss::effective_upscaler()),
            }
        }
        Link::RayReconstruction => {
            let text = chosen(&s.opts[opt(s, UPSCALER).ok()?]);
            Some(u8::from(text.is_some_and(|t| t.eq_ignore_ascii_case(DLSS_RR))))
        }
        Link::Kept { key, var, values, .. } => {
            let env = var.filter(|v| user_fixed(v)).map(|var| std::env::var(var).ok());
            // larp-brutal: started by the launcher, a start option of its options.ini shows as it has it.
            if env.is_none()
                && let (Some(path), Some((option, words))) = (launcher::options_path(), launcher::option(id))
            {
                return launcher::index(&path, option, words).and_then(index);
            }
            let kept = kept_text(key, env, menu::value(s, key));
            // Inherit the former F9 counter until the user chooses a HUD mode.
            // An explicit off must survive the next settings snapshot.
            if id == SettingId::PerfHud && kept.is_none() {
                let legacy = std::env::var("LARP_PERF_OVERLAY").ok().or_else(|| menu::value(s, "perf_overlay"));
                return Some(inherited_hud(legacy.as_deref()));
            }
            kept_index(key, values, kept.as_deref().map(str::trim).unwrap_or("")).and_then(index)
        }
    }
}

fn inherited_hud(legacy: Option<&str>) -> u8 {
    use larp_gpu::overlay::perf::Size;
    match legacy.map(Size::from_setting) {
        Some(Size::Off) => value::HUD_OFF,
        None | Some(Size::Small) => value::HUD_COMPACT,
        Some(Size::Medium) => value::HUD_EXPANDED,
    }
}

fn upscaler_index(upscaler: u32) -> Option<u8> {
    use larp_gpu::dlss;
    let text = match upscaler {
        dlss::DLSS | dlss::DLSS_RR => DLSS,
        dlss::FSR => "fsr",
        dlss::XESS => "xess",
        dlss::OWN => "off",
        _ => return None,
    };
    upscaler_row(text)
}

fn upscaler_row(text: &str) -> Option<u8> {
    let text = if text == DLSS_RR { DLSS } else { text };
    UPSCALERS.iter().position(|u| *u == text).and_then(|i| u8::try_from(i).ok())
}

/// larp-brutal: why row `id` cannot be changed now. HDR Output only while Windows HDR is on for the game's
/// monitor: larp never switches Windows HDR (that changed it for other games too), so the player does.
fn lock_note(id: SettingId) -> Option<LockNote> {
    if id != SettingId::Hdr {
        return None;
    }
    #[cfg(test)]
    {
        tests::HDR_NOTE.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        use larp_gpu::hdrauto::WindowsHdr;
        match larp_gpu::hdrauto::windows_hdr() {
            Some(WindowsHdr::Off) => Some(LockNote::NEEDS_WINDOWS_HDR),
            Some(WindowsHdr::NotSupported) => Some(LockNote::NO_HDR_MONITOR),
            Some(WindowsHdr::On) | None => None,
        }
    }
}

/// A variable the user set (env.ini, the command line), not the menu's file nor the launcher's options.
fn user_fixed(var: &str) -> bool {
    extra::fixed_by_user(var) && !launcher::set_from_options(var)
}

/// larp-brutal: the start options F10 shares with the launcher's options.ini. Started by the launcher
/// (`LARP_OPTIONS_INI`, and `LARP_FROM_OPTIONS` naming the variables it set from that file), F10 reads
/// and writes them there, so the launcher and F10 agree and the next start takes F10's choice.
mod launcher {
    use std::path::{Path, PathBuf};

    use larp_ingame_ui::SettingId;

    /// The options.ini key of row `id` and its words, one for each of the row's values.
    pub(super) fn option(id: SettingId) -> Option<(&'static str, &'static [&'static str])> {
        Some(match id {
            SettingId::DlssPreset => ("dlss_preset", &["default", "j", "k", "l", "m"]),
            SettingId::StreamlineFg => ("streamline", &["off", "on"]),
            SettingId::RtQuality => ("rt_ultra", &["off", "crisp", "max", "auto", "raw", "rr"]),
            SettingId::Hdr => ("hdr", &["off", "on"]),
            SettingId::Prompts => ("prompts", &["auto", "xbox", "playstation", "keys"]),
            _ => return None,
        })
    }

    /// What the launcher takes when options.ini leaves `key` out.
    fn default_of(key: &str) -> &'static str {
        match key {
            "streamline" => "on",
            "dlss_preset" => "default",
            "prompts" => "auto",
            _ => "off",
        }
    }

    pub(super) fn options_path() -> Option<PathBuf> {
        std::env::var_os("LARP_OPTIONS_INI").map(PathBuf::from).filter(|p| p.is_file())
    }

    pub(super) fn set_from_options(var: &str) -> bool {
        std::env::var("LARP_FROM_OPTIONS").is_ok_and(|list| list.split(',').any(|v| v.trim().eq_ignore_ascii_case(var)))
    }

    /// `key`'s value in the options file at `path` (`key = value` lines, `;` comments), its default when
    /// left out.
    pub(super) fn value(path: &Path, key: &str) -> String {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        text.lines()
            .filter_map(|l| l.split([';', '#']).next()?.split_once('='))
            .filter(|(k, _)| bare(k).eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim().to_ascii_lowercase())
            .last()
            .unwrap_or_else(|| default_of(key).to_owned())
    }

    /// A key as written: spaces and a byte order mark (PowerShell's utf8 puts one first) left out.
    fn bare(k: &str) -> &str {
        k.trim().trim_start_matches('\u{feff}').trim()
    }

    pub(super) fn index(path: &Path, key: &str, words: &[&str]) -> Option<usize> {
        let v = value(path, key);
        words.iter().position(|w| w.eq_ignore_ascii_case(&v))
    }

    /// `key = word` in the options file: its line changed in place, else one added; the rest as it was.
    pub(super) fn write(path: &Path, key: &str, word: &str) -> std::io::Result<()> {
        let text = std::fs::read_to_string(path)?;
        let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut found = false;
        let mut lines: Vec<String> = text
            .lines()
            .map(|l| {
                let is_key = l.split([';', '#']).next().and_then(|l| l.split_once('=')).is_some_and(|(k, _)| bare(k).eq_ignore_ascii_case(key));
                if is_key && !found {
                    found = true;
                    // The launcher writes its file with a byte order mark: kept on the first line.
                    let bom = if l.starts_with('\u{feff}') { "\u{feff}" } else { "" };
                    format!("{bom}{key} = {word}")
                } else {
                    l.to_owned()
                }
            })
            .collect();
        if !found {
            lines.push(format!("{key} = {word}"));
        }
        let mut out = lines.join(nl);
        if text.ends_with('\n') || !found {
            out.push_str(nl);
        }
        std::fs::write(path, out)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn an_option_is_read_changed_in_place_and_added_when_missing() {
            let dir = std::env::temp_dir().join(format!("larp-launcher-options-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join("options.ini");
            std::fs::write(&path, "; header\r\ndlss_preset = k\r\nstreamline = on ; note\r\n").unwrap();
            assert_eq!(value(&path, "dlss_preset"), "k");
            assert_eq!(index(&path, "dlss_preset", &["default", "j", "k", "l", "m"]), Some(2));
            assert_eq!(value(&path, "rt_ultra"), "off", "left out: the launcher's default");
            assert_eq!(value(&path, "prompts"), "auto");
            write(&path, "dlss_preset", "j").unwrap();
            write(&path, "rt_ultra", "crisp").unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(text, "; header\r\ndlss_preset = j\r\nstreamline = on ; note\r\nrt_ultra = crisp\r\n");
            assert_eq!(value(&path, "rt_ultra"), "crisp");

            // As the launcher writes it: a byte order mark before the first key.
            std::fs::write(&path, "\u{feff}hdr = on\r\n# note\r\nprompts = xbox # mine\r\n").unwrap();
            assert_eq!(value(&path, "hdr"), "on");
            assert_eq!(value(&path, "prompts"), "xbox");
            write(&path, "hdr", "off").unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), "\u{feff}hdr = off\r\n# note\r\nprompts = xbox # mine\r\n");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

fn kept_text(key: &str, env: Option<Option<String>>, saved: Option<String>) -> Option<String> {
    match env {
        Some(env) => env.map(|v| env_alias(key, v.trim()).to_owned()),
        None => saved,
    }
}

fn env_alias<'a>(key: &str, kept: &'a str) -> &'a str {
    match key {
        "fg_backend" if kept.eq_ignore_ascii_case("sl") => "streamline",
        PAD_CHORD if kept == "0" => "",
        _ => kept,
    }
}

fn fixed(s: &State, id: SettingId) -> bool {
    let by_env = |key: &str| opt(s, key).is_ok_and(|o| s.opts[o].env.is_some());
    match link(id) {
        Link::Unbacked => false,
        Link::Kept { var, .. } => var.is_some_and(user_fixed),
        Link::Opt { key, .. } => by_env(key),
        Link::Upscaler | Link::RayReconstruction => by_env(UPSCALER),
    }
}

fn hinted(settings: Settings) -> Settings {
    if larp_gpu::overlay::ingame::hint_disabled(std::env::vars()) {
        settings.with(SettingId::BootHint, value::OFF)
    } else {
        settings
    }
}

fn kept_index(key: &str, values: &[&str], kept: &str) -> Option<usize> {
    values.iter().position(|v| v.eq_ignore_ascii_case(kept)).or_else(|| {
        let start = extra::STARTS.iter().find(|st| st.key == key)?;
        let default = start.values.first()?.0;
        if default.eq_ignore_ascii_case(kept) { values.iter().position(|v| v.is_empty()) } else { None }
    })
}

fn boot_from(s: &State) -> Settings {
    SettingId::ALL.into_iter().fold(Settings::defaults(), |settings, id| match shown(s, id) {
        Some(v) => settings.with(id, v),
        None if matches!(link(id), Link::Unbacked) => settings,
        None => settings.with_unknown(id),
    })
}

fn timing(s: &State, id: SettingId) -> Takes {
    match link(id) {
        Link::Unbacked => id.spec().when,
        Link::Kept { takes, .. } => takes,
        Link::Opt { key, .. } => opt(s, key).map_or(id.spec().when, |o| takes(s.opts[o].when(s.live))),
        Link::Upscaler | Link::RayReconstruction => opt(s, UPSCALER).map_or(id.spec().when, |o| takes(s.opts[o].when(s.live))),
    }
}

/// The overlay's settings as the settings file, the menu's own file and the
/// environment have them; the catalog's defaults before the file is read.
pub fn overlay_boot() -> Settings {
    hinted(state().as_ref().map_or_else(Settings::defaults, boot_from))
}

/// The in-game overlay's view of the layer's settings: changes go through
/// the same paths as the menu and are kept in the same files.
pub struct OverlaySettings;

impl OverlayHost for OverlaySettings {
    fn apply_live_setting(&mut self, id: SettingId, value: u8, _when: Takes) -> Result<Takes, HostError> {
        let mut guard = state();
        let s = guard.as_mut().ok_or(HostError::Unavailable)?;
        let result = apply(s, id, value);
        match result {
            // larp-brutal: as the full menu's line, so a run's log shows each change F10 made.
            Ok(when) => println!(
                "settings       overlay: {} -> {}, {}",
                id.spec().label,
                id.spec().options.get(usize::from(value)).copied().unwrap_or("?"),
                match when {
                    Takes::Now => "at once",
                    Takes::Reset => "at the title's frame reset",
                    Takes::Start => "at the next start",
                }
            ),
            Err(e) => tracing::warn!(?id, value, ?e, "in-game overlay: setting not applied"),
        }
        result
    }

    fn persist_setting(&mut self, id: SettingId, value: u8) -> Result<(), HostError> {
        let mut guard = state();
        let s = guard.as_mut().ok_or(HostError::Unavailable)?;
        let result = persist(s, id, value);
        if let Err(e) = result {
            tracing::warn!(?id, value, ?e, "in-game overlay: setting not saved");
        }
        result
    }

    fn undo_last(&mut self, restored: &[(SettingId, u8)]) {
        println!("settings       overlay: undid {} change(s)", restored.len());
    }

    fn current_display_info(&self) -> DisplayInfo {
        let (width, height) = super::requested_resolution().unwrap_or((1920, 1080));
        let hdr = larp_gpu::hdr::hdr_active();
        let peak_nits = larp_gpu::hdr::display_info().map_or(0, |[_, max, _]| max.clamp(0.0, f32::from(u16::MAX)) as u16);
        DisplayInfo {
            width,
            height,
            refresh_hz: refresh_hz(),
            vrr: larp_gpu::overlay::ingame::variable_refresh(),
            hdr,
            peak_nits,
        }
    }

    fn trigger_toast(&mut self, kind: ToastKind) {
        tracing::debug!(?kind, "in-game overlay: toast");
    }

    fn timing(&self, id: SettingId) -> Takes {
        state().as_ref().map_or(id.spec().when, |s| timing(s, id))
    }

    fn current(&self, id: SettingId) -> Option<u8> {
        state().as_ref().and_then(|s| shown(s, id))
    }

    fn open_full_menu(&mut self) -> bool {
        menu::ask_full()
    }

    fn snapshot(&self) -> Option<Settings> {
        state().as_ref().map(boot_from).map(hinted)
    }

    fn fixed(&self, id: SettingId) -> bool {
        state().as_ref().is_some_and(|s| fixed(s, id))
    }

    fn lock_note(&self, id: SettingId) -> Option<LockNote> {
        lock_note(id)
    }

    fn request_bug_bundle(&mut self) -> Result<(), HostError> {
        if larp_gpu::bug_bundle::request() { Ok(()) } else { Err(HostError::Rejected) }
    }

    fn poll_bundle_toast(&mut self) -> Option<BundleNotice> {
        larp_gpu::bug_bundle::take_notice()
    }

    fn poll_nr_toast(&mut self) -> Option<u8> {
        super::menu::take_nr_toast()
    }
}

fn refresh_hz() -> u16 {
    use windows_sys::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    let mut mode = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
    let read = unsafe { EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut mode) };
    if read != 0 && mode.dmDisplayFrequency > 1 { u16::try_from(mode.dmDisplayFrequency).unwrap_or(u16::MAX) } else { 0 }
}

#[cfg(test)]
mod tests;
