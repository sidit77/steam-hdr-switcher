use crate::defs::{DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR, DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2, DISPLAYCONFIG_DEVICE_INFO_SET_HDR_STATE, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2_FLAGS, DISPLAYCONFIG_SET_HDR_STATE, DISPLAYCONFIG_SET_HDR_STATE_FLAGS};
use std::fmt::{Debug, Formatter};
use std::ptr::null_mut;
use windows_sys::Win32::Devices::Display::{DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE, QDC_ONLY_ACTIVE_PATHS};
use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_GEN_FAILURE, ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED, ERROR_SUCCESS, LUID, WIN32_ERROR};
use windows_sys::Win32::Graphics::Gdi::{DISPLAYCONFIG_PATH_ACTIVE, DISPLAYCONFIG_PATH_MODE_IDX_INVALID, DISPLAYCONFIG_PATH_SOURCE_MODE_IDX_INVALID, DISPLAYCONFIG_PATH_SUPPORT_VIRTUAL_MODE};

#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct AdapterId(LUID);

impl Debug for AdapterId {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f
            .debug_tuple("DisplayAdapterId")
            .field(&((self.0.HighPart as u64) << 32 | (self.0.LowPart as u64)))
            .finish()
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Display {
    pub source: DisplaySource,
    pub target: DisplayTarget,
}

#[derive(Copy, Clone, Debug)]
pub struct DisplaySource {
    pub id: u32,
    pub position: Option<(i32, i32)>,
}

#[derive(Copy, Clone, Debug)]
pub struct DisplayTarget {
    pub adapter_id: AdapterId,
    pub id: u32
}

impl Display {

    pub fn enumerate() -> Result<Vec<Display>, DisplayConfigError> {
        let mut paths = Vec::new();
        let mut modes = Vec::new();

        loop {
            let mut path_count = 0;
            let mut mode_count = 0;
            ck_err(unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) })?;
            paths.resize(path_count as usize, Default::default());
            modes.resize(mode_count as usize, Default::default());
            let err = ck_err(unsafe {
                QueryDisplayConfig(
                    QDC_ONLY_ACTIVE_PATHS,
                    &mut path_count,
                    paths.as_mut_ptr(),
                    &mut mode_count,
                    modes.as_mut_ptr(),
                    null_mut(),
                )
            });
            match err {
                Ok(()) => break,
                Err(DisplayConfigError::InsufficientBuffer) => continue,
                Err(e) => return Err(e),
            }
        }

        let displays = paths
            .iter()
            .filter(|path| (path.flags & DISPLAYCONFIG_PATH_ACTIVE) != 0)
            .map(|path| {
                let source_mode_idx = match (path.flags & DISPLAYCONFIG_PATH_SUPPORT_VIRTUAL_MODE) == 0 {
                    true => Some(unsafe { path.sourceInfo.Anonymous.modeInfoIdx })
                        .filter(|idx| *idx != DISPLAYCONFIG_PATH_MODE_IDX_INVALID),
                    false => Some(unsafe { path.targetInfo.Anonymous.Anonymous._bitfield >> 16 })
                        .filter(|idx| *idx != DISPLAYCONFIG_PATH_SOURCE_MODE_IDX_INVALID),
                };

                let source_position = source_mode_idx
                    .and_then(|idx| modes.get(idx as usize))
                    .filter(|mode| mode.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE)
                    .map(|mode| unsafe { mode.Anonymous.sourceMode})
                    .map(|mode| (mode.position.x, mode.position.y));

                Display {
                    source: DisplaySource {
                        id: path.sourceInfo.id,
                        position: source_position,
                    },
                    target: DisplayTarget {
                        adapter_id: AdapterId(path.targetInfo.adapterId),
                        id: path.targetInfo.id
                    },
                }
            })
            .collect();

        Ok(displays)
    }

    pub fn is_primary(&self) -> bool {
        self.source.position == Some((0, 0))
    }

    pub fn set_hdr_state(&self, hdr_enabled: bool) -> Result<(), DisplayConfigError> {
        let info = DISPLAYCONFIG_SET_HDR_STATE {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_SET_HDR_STATE,
                size: size_of::<DISPLAYCONFIG_SET_HDR_STATE>() as u32,
                adapterId: self.target.adapter_id.0,
                id: self.target.id,
            },
            flags: hdr_enabled
                .then_some(DISPLAYCONFIG_SET_HDR_STATE_FLAGS::ENABLE_HDR)
                .unwrap_or_default()
        };
        ck_err(unsafe { DisplayConfigSetDeviceInfo(&info.header) as _ })
    }

    pub fn get_hdr_state(self) -> Result<HdrState, DisplayConfigError> {
        let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2 {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2,
                size: size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2>() as u32,
                adapterId: self.target.adapter_id.0,
                id: self.target.id,
            },
            ..Default::default()
        };

        ck_err(unsafe { DisplayConfigGetDeviceInfo(&mut info.header) as _ })?;

        if !info.flags.contains(DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2_FLAGS::HIGH_DYNAMIC_RANGE_SUPPORTED) {
            return Ok(HdrState::Unsupported);
        }

        match info.activeColorMode {
            DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR => Ok(HdrState::Enabled),
            _ => Ok(HdrState::Disabled)
        }

    }

}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
pub enum HdrState {
    #[default]
    Unsupported,
    Enabled,
    Disabled
}


#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum DisplayConfigError {
    InvalidParameter,
    NotSupported,
    AccessDenied,
    InsufficientBuffer,
    GenericFailure,
    Unknown(WIN32_ERROR)
}

fn ck_err(err: WIN32_ERROR) -> Result<(), DisplayConfigError> {
    match err {
        ERROR_SUCCESS => Ok(()),
        ERROR_INVALID_PARAMETER => Err(DisplayConfigError::InvalidParameter),
        ERROR_NOT_SUPPORTED => Err(DisplayConfigError::NotSupported),
        ERROR_ACCESS_DENIED => Err(DisplayConfigError::AccessDenied),
        ERROR_INSUFFICIENT_BUFFER => Err(DisplayConfigError::InsufficientBuffer),
        ERROR_GEN_FAILURE => Err(DisplayConfigError::GenericFailure),
        e => Err(DisplayConfigError::Unknown(e)),
    }
}

