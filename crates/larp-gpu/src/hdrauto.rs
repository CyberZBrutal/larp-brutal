//! Windows HDR on the game's monitor (`LARP_MONITOR`, else the primary), read only. larp-brutal: the game never
//! switches Windows HDR on or off (that changed it for other games too, and a game that did not end cleanly left
//! it on); HDR10 output is offered only while Windows has HDR on, and the game runs in SDR otherwise.
//! Read with Windows' display-config calls, after RHI's HDR Auto-Toggle (RankFTW/RHI, GPL-3.0).


#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Luid {
    low: u32,
    high: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Header {
    kind: u32,
    size: u32,
    adapter: Luid,
    id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PathInfo {
    source_adapter: Luid,
    source_id: u32,
    source_mode: u32,
    source_flags: u32,
    target_adapter: Luid,
    target_id: u32,
    target_rest: [u32; 9],
    flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ModeInfo {
    bytes: [u32; 16],
}

#[repr(C)]
struct ColorInfo {
    header: Header,
    value: u32,
    encoding: u32,
    bits: u32,
}

#[repr(C)]
struct SourceName {
    header: Header,
    name: [u16; 32],
}

const QDC_ONLY_ACTIVE_PATHS: u32 = 2;
const GET_SOURCE_NAME: u32 = 1;
const GET_ADVANCED_COLOR_INFO: u32 = 9;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDisplayConfigBufferSizes(flags: u32, paths: *mut u32, modes: *mut u32) -> i32;
    fn QueryDisplayConfig(flags: u32, paths: *mut u32, path: *mut PathInfo, modes: *mut u32, mode: *mut ModeInfo, topology: *mut u32) -> i32;
    fn DisplayConfigGetDeviceInfo(packet: *mut Header) -> i32;
}

/// The active display path whose source is the GDI device `device` (`\\.\DISPLAY1`): its target.
fn target_of(device: &str) -> Option<(Luid, u32)> {
    let (mut np, mut nm) = (0u32, 0u32);
    // SAFETY: Windows' own calls with buffers of the sizes it gives.
    unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != 0 {
            return None;
        }
        let mut paths = vec![PathInfo { source_adapter: Luid::default(), source_id: 0, source_mode: 0, source_flags: 0, target_adapter: Luid::default(), target_id: 0, target_rest: [0; 9], flags: 0 }; np as usize];
        let mut modes = vec![ModeInfo { bytes: [0; 16] }; nm as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, paths.as_mut_ptr(), &mut nm, modes.as_mut_ptr(), std::ptr::null_mut()) != 0 {
            return None;
        }
        for p in &paths[..np as usize] {
            let mut n = SourceName {
                header: Header { kind: GET_SOURCE_NAME, size: size_of::<SourceName>() as u32, adapter: p.source_adapter, id: p.source_id },
                name: [0; 32],
            };
            if DisplayConfigGetDeviceInfo(&mut n.header) != 0 {
                continue;
            }
            let end = n.name.iter().position(|&c| c == 0).unwrap_or(32);
            if String::from_utf16_lossy(&n.name[..end]).eq_ignore_ascii_case(device) {
                return Some((p.target_adapter, p.target_id));
            }
        }
    }
    None
}

/// (supported, on) of HDR on a target.
fn state(t: (Luid, u32)) -> Option<(bool, bool)> {
    let mut c = ColorInfo { header: Header { kind: GET_ADVANCED_COLOR_INFO, size: size_of::<ColorInfo>() as u32, adapter: t.0, id: t.1 }, value: 0, encoding: 0, bits: 0 };
    // SAFETY: a packet of the size it says.
    (unsafe { DisplayConfigGetDeviceInfo(&mut c.header) } == 0).then_some((c.value & 1 != 0, c.value & 2 != 0))
}

/// Windows HDR on a monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsHdr {
    On,
    Off,
    /// The monitor cannot show HDR.
    NotSupported,
}

/// Windows HDR on the game's monitor now; `None` when it could not be read.
pub fn windows_hdr() -> Option<WindowsHdr> {
    let device = crate::monitor::device_for_hdr();
    state(target_of(&device)?).map(|(supported, on)| match (supported, on) {
        (_, true) => WindowsHdr::On,
        (true, false) => WindowsHdr::Off,
        (false, false) => WindowsHdr::NotSupported,
    })
}

/// At the start: says what HDR10 output will do, Windows HDR left as it is.
pub fn start() {
    let hdr = std::env::var("LARP_HDR").is_ok_and(|v| matches!(v.trim(), "1" | "on" | "true"));
    if !hdr {
        return;
    }
    let device = crate::monitor::device_for_hdr();
    match windows_hdr() {
        Some(WindowsHdr::On) => tracing::info!(device, "HDR: Windows HDR is on; HDR10 output"),
        Some(WindowsHdr::Off) => tracing::warn!(device, "HDR: Windows HDR is off, so the game runs in SDR (turn it on in Windows to use HDR; larp does not change it)"),
        Some(WindowsHdr::NotSupported) => tracing::info!(device, "HDR: this monitor cannot show HDR; the game runs in SDR"),
        None => tracing::info!(device, "HDR: the monitor's HDR state not read"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn layouts() {
        assert_eq!(size_of::<super::Header>(), 20);
        assert_eq!(size_of::<super::PathInfo>(), 72);
        assert_eq!(size_of::<super::ModeInfo>(), 64);
        assert_eq!(size_of::<super::ColorInfo>(), 32);
        assert_eq!(size_of::<super::SourceName>(), 84);
    }
}
