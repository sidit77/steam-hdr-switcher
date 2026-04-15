mod defs;

use crate::defs::{DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR, DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2, DISPLAYCONFIG_DEVICE_INFO_SET_HDR_STATE, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2_FLAGS, DISPLAYCONFIG_SET_HDR_STATE, DISPLAYCONFIG_SET_HDR_STATE_FLAGS};
use windows::Win32::Devices::Display::{DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE, DISPLAYCONFIG_PATH_INFO, QDC_ONLY_ACTIVE_PATHS};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, LUID, WIN32_ERROR};
use windows::Win32::Graphics::Gdi::{DISPLAYCONFIG_PATH_MODE_IDX_INVALID, DISPLAYCONFIG_PATH_SUPPORT_VIRTUAL_MODE};

fn get_display_modes() -> windows::core::Result<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>)> {
    let mut paths = Vec::new();
    let mut modes = Vec::new();

    loop {
        let mut path_count = 0;
        let mut mode_count = 0;
        unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count).ok()? };
        paths.resize(path_count as usize, Default::default());
        modes.resize(mode_count as usize, Default::default());
        let err = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                None,
            )
        };
        match err {
            ERROR_SUCCESS => return Ok((paths, modes)),
            ERROR_INSUFFICIENT_BUFFER => continue,
            _ => return Err(err.into()),
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct DisplayId {
    adapter_id: LUID,
    id: u32,
}

fn get_primary_display_id() -> DisplayId {
    let (paths, modes) = get_display_modes().unwrap();

    let primary = paths
        .iter()
        .find_map(|path| ((path.flags & DISPLAYCONFIG_PATH_SUPPORT_VIRTUAL_MODE) == 0)
            .then(|| unsafe { path.sourceInfo.Anonymous.modeInfoIdx })
            .filter(|idx| *idx != DISPLAYCONFIG_PATH_MODE_IDX_INVALID)
            .and_then(|idx| modes.get(idx as usize))
            .filter(|mode| mode.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE)
            .map(|mode| unsafe { mode.Anonymous.sourceMode })
            .filter(|mode| mode.position.x == 0 && mode.position.y == 0)
            .map(|_| path.targetInfo))
        .unwrap();

    DisplayId {
        adapter_id: primary.adapterId,
        id: primary.id,
    }
}

fn set_hdr_state(display: DisplayId, hdr_enabled: bool) -> windows::core::Result<()> {
    let info = DISPLAYCONFIG_SET_HDR_STATE {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_SET_HDR_STATE,
            size: size_of::<DISPLAYCONFIG_SET_HDR_STATE>() as u32,
            adapterId: display.adapter_id,
            id: display.id,
        },
        flags: hdr_enabled
            .then_some(DISPLAYCONFIG_SET_HDR_STATE_FLAGS::ENABLE_HDR)
            .unwrap_or_default()
    };
    unsafe { WIN32_ERROR(DisplayConfigSetDeviceInfo(&info.header) as _).ok() }
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
enum HdrState {
    #[default]
    Unsupported,
    Enabled,
    Disabled
}

fn get_hdr_state(display: DisplayId) -> HdrState {
    let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2 {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2,
            size: size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2>() as u32,
            adapterId: display.adapter_id,
            id: display.id,
        },
        ..Default::default()
    };

    unsafe { WIN32_ERROR(DisplayConfigGetDeviceInfo(&mut info.header) as _).ok().unwrap() };

    if !info.flags.contains(DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2_FLAGS::HIGH_DYNAMIC_RANGE_SUPPORTED) {
        return HdrState::Unsupported;
    }

    match info.activeColorMode {
        DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR => HdrState::Enabled,
        _ => HdrState::Disabled
    }

}


fn main() {
    println!("Hello, world!");
    println!("{:?}", std::env::args());
    let command = std::env::args_os().nth(1).unwrap();
    println!("Command: {}", command.display());

    let primary = get_primary_display_id();
    println!("Primary: {:?}", primary);

    println!("HDR state: {:?}", get_hdr_state(primary));

    set_hdr_state(primary, true).unwrap();

    println!("HDR state: {:?}", get_hdr_state(primary));

    std::process::Command::new(command)
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    println!("HDR state: {:?}", get_hdr_state(primary));
    set_hdr_state(primary, false).unwrap();
    println!("HDR state: {:?}", get_hdr_state(primary));

}
