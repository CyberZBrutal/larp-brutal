use crate::bundle::BundleNotice;
use crate::settings::{SettingId, Settings, When};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GamePauseState {
    Playing,
    NativePauseMenu,
    Cutscene,
    Frontend,
    Loading,
}

impl GamePauseState {
    pub fn allows_sheet(self) -> bool {
        self != GamePauseState::Cutscene
    }
}

/// Why a row cannot be changed now and what to do about it (larp-brutal): the row is drawn greyed with
/// `badge` under its name in place of "Set at launch", and `why` in its card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LockNote {
    pub badge: &'static str,
    pub why: [&'static str; 2],
}

impl LockNote {
    /// HDR Output while Windows HDR is off: larp never switches it, so HDR waits for the player to.
    pub const NEEDS_WINDOWS_HDR: LockNote = LockNote {
        badge: "Turn on Windows HDR to enable",
        why: [
            "Windows HDR is off, so the game runs in SDR.",
            "Turn it on (Win+Alt+B), then reopen F10.",
        ],
    };
    /// HDR Output on a monitor that cannot show HDR.
    pub const NO_HDR_MONITOR: LockNote = LockNote {
        badge: "This monitor has no HDR",
        why: [
            "Windows says this monitor cannot show HDR.",
            "The game runs in SDR on it.",
        ],
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayInfo {
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u16,
    pub vrr: bool,
    pub hdr: bool,
    pub peak_nits: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastKind {
    BootHint,
    AutoFixed,
    Undone,
    ApplyFailed(SettingId),
    SaveFailed(SettingId),
    BundleCapturing,
    Bundle(BundleNotice),
    /// F3 switched DLSS 5 neural rendering (larp-brutal): 0 off, 1 on, 2 on but its files are
    /// missing, 3 on but unavailable, 4 on but waiting for the DLSS upscaler.
    NeuralRendering(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HostError {
    Rejected,
    Unavailable,
    Io,
}

pub trait OverlayHost {
    fn apply_live_setting(
        &mut self,
        id: SettingId,
        value: u8,
        when: When,
    ) -> Result<When, HostError>;
    fn persist_setting(&mut self, id: SettingId, value: u8) -> Result<(), HostError>;
    fn undo_last(&mut self, restored: &[(SettingId, u8)]);
    fn current_display_info(&self) -> DisplayInfo;
    fn trigger_toast(&mut self, kind: ToastKind);

    /// When a change to `id` takes effect in this host.
    fn timing(&self, id: SettingId) -> When {
        id.spec().when
    }

    /// The value the host now holds for `id`, read back after a linked setting changed it.
    fn current(&self, _id: SettingId) -> Option<u8> {
        None
    }

    /// Asks the host to open its full settings menu; returns whether it will.
    fn open_full_menu(&mut self) -> bool {
        false
    }

    /// Every value the host now holds, read again each time the sheet opens; `None` keeps the sheet's own.
    fn snapshot(&self) -> Option<Settings> {
        None
    }

    /// Whether `id` is fixed for this run outside the sheet, so the sheet shows it locked.
    fn fixed(&self, _id: SettingId) -> bool {
        false
    }

    /// Why `id` cannot be changed now (larp-brutal): the sheet shows it locked, with this note. Read each time
    /// the sheet opens.
    fn lock_note(&self, _id: SettingId) -> Option<LockNote> {
        None
    }

    /// Asks the host for a bug bundle: the next frame's picture, the logs, settings and save, zipped.
    fn request_bug_bundle(&mut self) -> Result<(), HostError> {
        Err(HostError::Unavailable)
    }

    /// How the bundle last asked for ended, once it has; `None` while it is still being made.
    fn poll_bundle_toast(&mut self) -> Option<BundleNotice> {
        None
    }

    /// What a hotkey last switched DLSS 5 neural rendering to, once (see [`ToastKind::NeuralRendering`]).
    fn poll_nr_toast(&mut self) -> Option<u8> {
        None
    }
}
