#![allow(non_camel_case_types, non_snake_case, dead_code)]

use bitflags::bitflags;
use windows::Win32::Devices::Display::{DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_TYPE};
use windows::Win32::Graphics::Gdi::DISPLAYCONFIG_COLOR_ENCODING;

pub const DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2: DISPLAYCONFIG_DEVICE_INFO_TYPE = DISPLAYCONFIG_DEVICE_INFO_TYPE(15i32);
pub const DISPLAYCONFIG_DEVICE_INFO_SET_HDR_STATE: DISPLAYCONFIG_DEVICE_INFO_TYPE = DISPLAYCONFIG_DEVICE_INFO_TYPE(16i32);

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct DISPLAYCONFIG_SET_HDR_STATE {
    pub header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    pub flags: DISPLAYCONFIG_SET_HDR_STATE_FLAGS,
}

bitflags! {
    #[derive(Default, Debug, Copy, Clone)]
    pub struct DISPLAYCONFIG_SET_HDR_STATE_FLAGS: u32 {
        const ENABLE_HDR = 0x1;
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2 {
    pub header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    pub flags: DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2_FLAGS,
    pub colorEncoding: DISPLAYCONFIG_COLOR_ENCODING,
    pub bitsPerColorChannel: u32,

    /// The active color mode for this monitor
    pub activeColorMode: DISPLAYCONFIG_ADVANCED_COLOR_MODE
}

bitflags! {
    #[derive(Default, Debug, Copy, Clone)]
    pub struct DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2_FLAGS: u32 {
        /// A type of advanced color is supported
        const ADVANCED_COLOR_SUPPORTED = 0x01;
        /// A type of advanced color is active (see currentColorMode for the specific advanced color mode)
        const ADVANCED_COLOR_ACTIVE = 0x2;
        /// System/OS policy is limiting advanced color options (see currentColorMode for the current mode)
        const ADVANCED_COLOR_LIMITED_BYPOLICY = 0x8;

        /// HDR is supported
        const HIGH_DYNAMIC_RANGE_SUPPORTED = 0x10;
        /// HDR is enabled by the user (but may not be active)
        const HIGH_DYNAMIC_RANGE_USER_ENABLED = 0x20;

        /// Wide color gamut is supported
        const WIDE_COLOR_SUPPORTED = 0x40;
        /// Wide color gamut is enabled by the user (but may not be active)
        const WIDE_COLOR_USER_ENABLED = 0x80;
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DISPLAYCONFIG_ADVANCED_COLOR_MODE(pub i32);

/// RGB888 composition, display-referred color, display-referred luminance
pub const DISPLAYCONFIG_ADVANCED_COLOR_MODE_SDR: DISPLAYCONFIG_ADVANCED_COLOR_MODE = DISPLAYCONFIG_ADVANCED_COLOR_MODE(0i32);
/// Advanced color (FP16 scRGB composition), scene-referred color, display-referred luminance
pub const DISPLAYCONFIG_ADVANCED_COLOR_MODE_WCG: DISPLAYCONFIG_ADVANCED_COLOR_MODE = DISPLAYCONFIG_ADVANCED_COLOR_MODE(1i32);
/// Advanced color (FP16 scRGB composition), scene-referred color, scene-referred luminance
pub const DISPLAYCONFIG_ADVANCED_COLOR_MODE_HDR: DISPLAYCONFIG_ADVANCED_COLOR_MODE = DISPLAYCONFIG_ADVANCED_COLOR_MODE(2i32);