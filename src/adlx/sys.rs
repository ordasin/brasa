// GENERADO por tools/gen_adlx.py desde el SDK ADLX de AMD (licencia MIT). No editar.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, clippy::all)]
use std::ffi::{c_char, c_void};

pub type ADLX_RESULT = i32;
pub const ADLX_OK: i32 = 0;
pub const ADLX_ALREADY_ENABLED: i32 = ADLX_OK + 1;
pub const ADLX_ALREADY_INITIALIZED: i32 = ADLX_ALREADY_ENABLED + 1;
pub const ADLX_FAIL: i32 = ADLX_ALREADY_INITIALIZED + 1;
pub const ADLX_INVALID_ARGS: i32 = ADLX_FAIL + 1;
pub const ADLX_BAD_VER: i32 = ADLX_INVALID_ARGS + 1;
pub const ADLX_UNKNOWN_INTERFACE: i32 = ADLX_BAD_VER + 1;
pub const ADLX_TERMINATED: i32 = ADLX_UNKNOWN_INTERFACE + 1;
pub const ADLX_ADL_INIT_ERROR: i32 = ADLX_TERMINATED + 1;
pub const ADLX_NOT_FOUND: i32 = ADLX_ADL_INIT_ERROR + 1;
pub const ADLX_INVALID_OBJECT: i32 = ADLX_NOT_FOUND + 1;
pub const ADLX_ORPHAN_OBJECTS: i32 = ADLX_INVALID_OBJECT + 1;
pub const ADLX_NOT_SUPPORTED: i32 = ADLX_ORPHAN_OBJECTS + 1;
pub const ADLX_PENDING_OPERATION: i32 = ADLX_NOT_SUPPORTED + 1;
pub const ADLX_GPU_INACTIVE: i32 = ADLX_PENDING_OPERATION + 1;
pub const ADLX_GPU_IN_USE: i32 = ADLX_GPU_INACTIVE + 1;
pub const ADLX_TIMEOUT_OPERATION: i32 = ADLX_GPU_IN_USE + 1;
pub const ADLX_NOT_ACTIVE: i32 = ADLX_TIMEOUT_OPERATION + 1;
pub const ADLX_RESET_NEEDED: i32 = ADLX_NOT_ACTIVE + 1;
pub type ADLX_HG_TYPE = i32;
pub const NONE: i32 = 0;
pub const AMD: i32 = NONE + 1;
pub const OTHER: i32 = AMD + 1;
pub type ADLX_ASIC_FAMILY_TYPE = i32;
pub const ASIC_UNDEFINED: i32 = 0;
pub const ASIC_RADEON: i32 = ASIC_UNDEFINED + 1;
pub const ASIC_FIREPRO: i32 = ASIC_RADEON + 1;
pub const ASIC_FIREMV: i32 = ASIC_FIREPRO + 1;
pub const ASIC_FIRESTREAM: i32 = ASIC_FIREMV + 1;
pub const ASIC_FUSION: i32 = ASIC_FIRESTREAM + 1;
pub const ASIC_EMBEDDED: i32 = ASIC_FUSION + 1;
pub type ADLX_PCI_BUS_TYPE = i32;
pub const UNDEFINED: i32 = 0;
pub const PCI: i32 = UNDEFINED + 1;
pub const AGP: i32 = PCI + 1;
pub const PCIE: i32 = AGP + 1;
pub const PCIE_2_0: i32 = PCIE + 1;
pub const PCIE_3_0: i32 = PCIE_2_0 + 1;
pub const PCIE_4_0: i32 = PCIE_3_0 + 1;
pub const PCIE_5_0: i32 = PCIE_4_0 + 1;
pub type ADLX_DP_LINK_RATE = i32;
pub const DP_LINK_RATE_UNKNOWN: i32 = 0;
pub const DP_LINK_RATE_RBR: i32 = DP_LINK_RATE_UNKNOWN + 1;
pub const DP_LINK_RATE_2_16GBPS: i32 = DP_LINK_RATE_RBR + 1;
pub const DP_LINK_RATE_2_43GBPS: i32 = DP_LINK_RATE_2_16GBPS + 1;
pub const DP_LINK_RATE_HBR: i32 = DP_LINK_RATE_2_43GBPS + 1;
pub const DP_LINK_RATE_4_32GBPS: i32 = DP_LINK_RATE_HBR + 1;
pub const DP_LINK_RATE_HBR2: i32 = DP_LINK_RATE_4_32GBPS + 1;
pub const DP_LINK_RATE_HBR3: i32 = DP_LINK_RATE_HBR2 + 1;
pub const DP_LINK_RATE_UHBR10: i32 = DP_LINK_RATE_HBR3 + 1;
pub const DP_LINK_RATE_UHBR13D5: i32 = DP_LINK_RATE_UHBR10 + 1;
pub const DP_LINK_RATE_UHBR20: i32 = DP_LINK_RATE_UHBR13D5 + 1;
pub type ADLX_GPU_TYPE = i32;
pub const GPUTYPE_UNDEFINED: i32 = 0;
pub const GPUTYPE_INTEGRATED: i32 = GPUTYPE_UNDEFINED + 1;
pub const GPUTYPE_DISCRETE: i32 = GPUTYPE_INTEGRATED + 1;
pub type ADLX_DISPLAY_CONNECTOR_TYPE = i32;
pub const DISPLAY_CONTYPE_UNKNOWN: i32 = 0;
pub const DISPLAY_CONTYPE_VGA: i32 = DISPLAY_CONTYPE_UNKNOWN + 1;
pub const DISPLAY_CONTYPE_DVI_D: i32 = DISPLAY_CONTYPE_VGA + 1;
pub const DISPLAY_CONTYPE_DVI_I: i32 = DISPLAY_CONTYPE_DVI_D + 1;
pub const DISPLAY_CONTYPE_CVDONGLE_NTSC: i32 = DISPLAY_CONTYPE_DVI_I + 1;
pub const DISPLAY_CONTYPE_CVDONGLE_JPN: i32 = DISPLAY_CONTYPE_CVDONGLE_NTSC + 1;
pub const DISPLAY_CONTYPE_CVDONGLE_NONI2C_JPN: i32 = DISPLAY_CONTYPE_CVDONGLE_JPN + 1;
pub const DISPLAY_CONTYPE_CVDONGLE_NONI2C_NTSC: i32 = DISPLAY_CONTYPE_CVDONGLE_NONI2C_JPN + 1;
pub const DISPLAY_CONTYPE_PROPRIETARY: i32 = DISPLAY_CONTYPE_CVDONGLE_NONI2C_NTSC + 1;
pub const DISPLAY_CONTYPE_HDMI_TYPE_A: i32 = DISPLAY_CONTYPE_PROPRIETARY + 1;
pub const DISPLAY_CONTYPE_HDMI_TYPE_B: i32 = DISPLAY_CONTYPE_HDMI_TYPE_A + 1;
pub const DISPLAY_CONTYPE_SVIDEO: i32 = DISPLAY_CONTYPE_HDMI_TYPE_B + 1;
pub const DISPLAY_CONTYPE_COMPOSITE: i32 = DISPLAY_CONTYPE_SVIDEO + 1;
pub const DISPLAY_CONTYPE_RCA_3COMPONENT: i32 = DISPLAY_CONTYPE_COMPOSITE + 1;
pub const DISPLAY_CONTYPE_DISPLAYPORT: i32 = DISPLAY_CONTYPE_RCA_3COMPONENT + 1;
pub const DISPLAY_CONTYPE_EDP: i32 = DISPLAY_CONTYPE_DISPLAYPORT + 1;
pub const DISPLAY_CONTYPE_WIRELESSDISPLAY: i32 = DISPLAY_CONTYPE_EDP + 1;
pub const DISPLAY_CONTYPE_USB_TYPE_C: i32 = DISPLAY_CONTYPE_WIRELESSDISPLAY + 1;
pub type ADLX_DISPLAY_TYPE = i32;
pub const DISPLAY_TYPE_UNKOWN: i32 = 0;
pub const DISPLAY_TYPE_MONITOR: i32 = DISPLAY_TYPE_UNKOWN + 1;
pub const DISPLAY_TYPE_TELEVISION: i32 = DISPLAY_TYPE_MONITOR + 1;
pub const DISPLAY_TYPE_LCD_PANEL: i32 = DISPLAY_TYPE_TELEVISION + 1;
pub const DISPLAY_TYPE_DIGITAL_FLAT_PANEL: i32 = DISPLAY_TYPE_LCD_PANEL + 1;
pub const DISPLAY_TYPE_COMPONENT_VIDEO: i32 = DISPLAY_TYPE_DIGITAL_FLAT_PANEL + 1;
pub const DISPLAY_TYPE_PROJECTOR: i32 = DISPLAY_TYPE_COMPONENT_VIDEO + 1;
pub type ADLX_DISPLAY_SCAN_TYPE = i32;
pub const PROGRESSIVE: i32 = 0;
pub const INTERLACED: i32 = PROGRESSIVE + 1;
pub type ADLX_DISPLAY_TIMING_POLARITY = i32;
pub const POSITIVE: i32 = 0;
pub const NEGATIVE: i32 = POSITIVE + 1;
pub type ADLX_DISPLAY_TIMING_LIMITATION = i32;
pub const PIXEL_CLOCK_MAX: i32 = 650000;
pub const PIXEL_CLOCK_MIN: i32 = 0;
pub const REFRESH_RATE_MAX: i32 = 200;
pub const REFRESH_RATE_MIN: i32 = 1;
pub const RESOLUTION_MAX: i32 = 9999;
pub const RESOLUTION_MIN: i32 = 1;
pub type ADLX_GAMUT_SPACE = i32;
pub const GAMUT_SPACE_CCIR_709: i32 = 0;
pub const GAMUT_SPACE_CCIR_601: i32 = GAMUT_SPACE_CCIR_709 + 1;
pub const GAMUT_SPACE_ADOBE_RGB: i32 = GAMUT_SPACE_CCIR_601 + 1;
pub const GAMUT_SPACE_CIE_RGB: i32 = GAMUT_SPACE_ADOBE_RGB + 1;
pub const GAMUT_SPACE_CCIR_2020: i32 = GAMUT_SPACE_CIE_RGB + 1;
pub const GAMUT_SPACE_CUSTOM: i32 = GAMUT_SPACE_CCIR_2020 + 1;
pub type ADLX_WHITE_POINT = i32;
pub const WHITE_POINT_5000K: i32 = 0;
pub const WHITE_POINT_6500K: i32 = WHITE_POINT_5000K + 1;
pub const WHITE_POINT_7500K: i32 = WHITE_POINT_6500K + 1;
pub const WHITE_POINT_9300K: i32 = WHITE_POINT_7500K + 1;
pub const WHITE_POINT_CUSTOM: i32 = WHITE_POINT_9300K + 1;
pub type ADLX_GAMMA_TYPE = i32;
pub const UNKNOW: i32 = 0;
pub const DEGAMMA_RAMP: i32 = UNKNOW + 1;
pub const REGAMMA_RAMP: i32 = DEGAMMA_RAMP + 1;
pub const DEGAMMA_COEFFICIENTS: i32 = REGAMMA_RAMP + 1;
pub const REGAMMA_COEFFICIENTS: i32 = DEGAMMA_COEFFICIENTS + 1;
pub type ADLX_ORIENTATION = i32;
pub const ORIENTATION_LANDSCAPE: i32 = 0;
pub const ORIENTATION_PORTRAIT: i32 = 90;
pub const ORIENTATION_LANDSCAPE_FLIPPED: i32 = 180;
pub const ORIENTATION_PORTRAIT_FLIPPED: i32 = 270;
pub type ADLX_DESKTOP_TYPE = i32;
pub const DESKTOP_SINGLE: i32 = 0;
pub const DESKTOP_DUPLCATE: i32 = 1;
pub const DESKTOP_EYEFINITY: i32 = 2;
pub type ADLX_LOG_SEVERITY = i32;
pub const LDEBUG: i32 = 0;
pub const LWARNING: i32 = LDEBUG + 1;
pub const LERROR: i32 = LWARNING + 1;
pub type ADLX_LOG_DESTINATION = i32;
pub const LOCALFILE: i32 = 0;
pub const DBGVIEW: i32 = LOCALFILE + 1;
pub const APPLICATION: i32 = DBGVIEW + 1;
pub type ADLX_SCALE_MODE = i32;
pub const PRESERVE_ASPECT_RATIO: i32 = 0;
pub const FULL_PANEL: i32 = PRESERVE_ASPECT_RATIO + 1;
pub const CENTERED: i32 = FULL_PANEL + 1;
pub type ADLX_COLOR_DEPTH = i32;
pub const BPC_UNKNOWN: i32 = 0;
pub const BPC_6: i32 = BPC_UNKNOWN + 1;
pub const BPC_8: i32 = BPC_6 + 1;
pub const BPC_10: i32 = BPC_8 + 1;
pub const BPC_12: i32 = BPC_10 + 1;
pub const BPC_14: i32 = BPC_12 + 1;
pub const BPC_16: i32 = BPC_14 + 1;
pub type ADLX_PIXEL_FORMAT = i32;
pub const FORMAT_UNKNOWN: i32 = 0;
pub const RGB_444_FULL: i32 = FORMAT_UNKNOWN + 1;
pub const YCBCR_444: i32 = RGB_444_FULL + 1;
pub const YCBCR_422: i32 = YCBCR_444 + 1;
pub const RGB_444_LIMITED: i32 = YCBCR_422 + 1;
pub const YCBCR_420: i32 = RGB_444_LIMITED + 1;
pub type ADLX_TIMING_STANDARD = i32;
pub const CVT: i32 = 0;
pub const CVT_RB: i32 = CVT + 1;
pub const GTF: i32 = CVT_RB + 1;
pub const DMT: i32 = GTF + 1;
pub const MANUAL: i32 = DMT + 1;
pub type ADLX_WAIT_FOR_VERTICAL_REFRESH_MODE = i32;
pub const WFVR_ALWAYS_OFF: i32 = 0;
pub const WFVR_OFF_UNLESS_APP_SPECIFIES: i32 = WFVR_ALWAYS_OFF + 1;
pub const WFVR_ON_UNLESS_APP_SPECIFIES: i32 = WFVR_OFF_UNLESS_APP_SPECIFIES + 1;
pub const WFVR_ALWAYS_ON: i32 = WFVR_ON_UNLESS_APP_SPECIFIES + 1;
pub type ADLX_ANTI_ALIASING_MODE = i32;
pub const AA_MODE_USE_APP_SETTINGS: i32 = 0;
pub const AA_MODE_ENHANCE_APP_SETTINGS: i32 = AA_MODE_USE_APP_SETTINGS + 1;
pub const AA_MODE_OVERRIDE_APP_SETTINGS: i32 = AA_MODE_ENHANCE_APP_SETTINGS + 1;
pub type ADLX_ANTI_ALIASING_LEVEL = i32;
pub const AA_LEVEL_INVALID: i32 = 0;
pub const AA_LEVEL_2X: i32 = 2;
pub const AA_LEVEL_2XEQ: i32 = 3;
pub const AA_LEVEL_4X: i32 = 4;
pub const AA_LEVEL_4XEQ: i32 = 5;
pub const AA_LEVEL_8X: i32 = 8;
pub const AA_LEVEL_8XEQ: i32 = 9;
pub type ADLX_ANTI_ALIASING_METHOD = i32;
pub const AA_METHOD_MULTISAMPLING: i32 = 0;
pub const AA_METHOD_ADAPTIVE_MULTISAMPLING: i32 = AA_METHOD_MULTISAMPLING + 1;
pub const AA_METHOD_SUPERSAMPLING: i32 = AA_METHOD_ADAPTIVE_MULTISAMPLING + 1;
pub type ADLX_ANISOTROPIC_FILTERING_LEVEL = i32;
pub const AF_LEVEL_INVALID: i32 = 0;
pub const AF_LEVEL_X2: i32 = 2;
pub const AF_LEVEL_X4: i32 = 4;
pub const AF_LEVEL_X8: i32 = 8;
pub const AF_LEVEL_X16: i32 = 16;
pub type ADLX_TESSELLATION_MODE = i32;
pub const T_MODE_AMD_OPTIMIZED: i32 = 0;
pub const T_MODE_USE_APP_SETTINGS: i32 = T_MODE_AMD_OPTIMIZED + 1;
pub const T_MODE_OVERRIDE_APP_SETTINGS: i32 = T_MODE_USE_APP_SETTINGS + 1;
pub type ADLX_TESSELLATION_LEVEL = i32;
pub const T_LEVEL_OFF: i32 = 1;
pub const T_LEVEL_2X: i32 = 2;
pub const T_LEVEL_4X: i32 = 4;
pub const T_LEVEL_6X: i32 = 6;
pub const T_LEVEL_8X: i32 = 8;
pub const T_LEVEL_16X: i32 = 16;
pub const T_LEVEL_32X: i32 = 32;
pub const T_LEVEL_64X: i32 = 64;
pub type ADLX_MEMORYTIMING_DESCRIPTION = i32;
pub const MEMORYTIMING_DEFAULT: i32 = 0;
pub const MEMORYTIMING_FAST_TIMING: i32 = MEMORYTIMING_DEFAULT + 1;
pub const MEMORYTIMING_FAST_TIMING_LEVEL_2: i32 = MEMORYTIMING_FAST_TIMING + 1;
pub const MEMORYTIMING_AUTOMATIC: i32 = MEMORYTIMING_FAST_TIMING_LEVEL_2 + 1;
pub const MEMORYTIMING_MEMORYTIMING_LEVEL_1: i32 = MEMORYTIMING_AUTOMATIC + 1;
pub const MEMORYTIMING_MEMORYTIMING_LEVEL_2: i32 = MEMORYTIMING_MEMORYTIMING_LEVEL_1 + 1;
pub type ADLX_I2C_LINE = i32;
pub const I2C_LINE_OEM: i32 = 1;
pub const I2C_LINE_OD_CONTROL: i32 = I2C_LINE_OEM + 1;
pub const I2C_LINE_OEM2: i32 = I2C_LINE_OD_CONTROL + 1;
pub const I2C_LINE_OEM3: i32 = I2C_LINE_OEM2 + 1;
pub const I2C_LINE_OEM4: i32 = I2C_LINE_OEM3 + 1;
pub const I2C_LINE_OEM5: i32 = I2C_LINE_OEM4 + 1;
pub const I2C_LINE_OEM6: i32 = I2C_LINE_OEM5 + 1;
pub type ADLX_SYNC_ORIGIN = i32;
pub const SYNC_ORIGIN_UNKNOWN: i32 = 1;
pub const SYNC_ORIGIN_INTERNAL: i32 = SYNC_ORIGIN_UNKNOWN + 1;
pub const SYNC_ORIGIN_EXTERNAL: i32 = SYNC_ORIGIN_INTERNAL + 1;
pub type ADLX_3DLUT_TRANSFER_FUNCTION = i32;
pub const TF_SRGB: i32 = 1;
pub const TF_PQ: i32 = TF_SRGB + 1;
pub const TF_G22: i32 = TF_PQ + 1;
pub type ADLX_3DLUT_COLORSPACE = i32;
pub const CS_SRGB: i32 = 1;
pub const CS_BT2020: i32 = CS_SRGB + 1;
pub const CS_DCIP3: i32 = CS_BT2020 + 1;
pub const CS_NATIVE: i32 = CS_DCIP3 + 1;
pub type ADLX_SSM_BIAS_MODE = i32;
pub const SSM_BIAS_AUTO: i32 = 0;
pub const SSM_BIAS_MANUAL: i32 = SSM_BIAS_AUTO + 1;
pub type ADLX_SMARTSHIFT_ECO_INACTIVE_REASON = i32;
pub const INACTIVE_REASON_UNKNOWN: i32 = 0;
pub const INACTIVE_REASON_PRIMARY_DISPLAY_CONNECTED_TO_DGPU: i32 = INACTIVE_REASON_UNKNOWN + 1;
pub const INACTIVE_REASON_DETACHABLE_GPU_CONNECTED: i32 = INACTIVE_REASON_PRIMARY_DISPLAY_CONNECTED_TO_DGPU + 1;
pub const INACTIVE_REASON_SESSION_INACTIVE: i32 = INACTIVE_REASON_DETACHABLE_GPU_CONNECTED + 1;
pub const INACTIVE_REASON_MULTIPLE_SESSION_ACTIVE: i32 = INACTIVE_REASON_SESSION_INACTIVE + 1;
pub type ADLX_ANTILAG_STATE = i32;
pub const ANTILAG: i32 = 0;
pub const ANTILAGNEXT: i32 = ANTILAG + 1;
pub type ADLX_MGPU_MODE = i32;
pub const MGPU_NONE: i32 = 0;
pub const MGPU_PRIMARY: i32 = MGPU_NONE + 1;
pub const MGPU_SECONDARY: i32 = MGPU_PRIMARY + 1;
pub type ADLX_APP_GPU_DEPENDENCY = i32;
pub const APP_GPU_UNKNOWN: i32 = 0;
pub const APP_GPU_BOUND: i32 = APP_GPU_UNKNOWN + 1;
pub const APP_GPU_NOT_BOUND: i32 = APP_GPU_BOUND + 1;
pub type ADLX_GFX_IP_VERSION = i32;
pub const GFX_IP_VERSION_UNKNOWN: i32 = 0;
pub const GFX_IP_VERSION_4: i32 = GFX_IP_VERSION_UNKNOWN + 1;
pub const GFX_IP_VERSION_5: i32 = GFX_IP_VERSION_4 + 1;
pub const GFX_IP_VERSION_6: i32 = GFX_IP_VERSION_5 + 1;
pub const GFX_IP_VERSION_7: i32 = GFX_IP_VERSION_6 + 1;
pub const GFX_IP_VERSION_8: i32 = GFX_IP_VERSION_7 + 1;
pub const GFX_IP_VERSION_9: i32 = GFX_IP_VERSION_8 + 1;
pub const GFX_IP_VERSION_10_1: i32 = GFX_IP_VERSION_9 + 1;
pub const GFX_IP_VERSION_10_2: i32 = GFX_IP_VERSION_10_1 + 1;
pub const GFX_IP_VERSION_10_3: i32 = GFX_IP_VERSION_10_2 + 1;
pub const GFX_IP_VERSION_11_0: i32 = GFX_IP_VERSION_10_3 + 1;
pub const GFX_IP_VERSION_12_0: i32 = GFX_IP_VERSION_11_0 + 1;
pub type ADLX_AFMF_SEARCH_MODE_TYPE = i32;
pub const AFMF_SEARCH_MODE_AUTO: i32 = 0;
pub const AFMF_SEARCH_MODE_STANDARD: i32 = AFMF_SEARCH_MODE_AUTO + 1;
pub const AFMF_SEARCH_MODE_HIGH: i32 = AFMF_SEARCH_MODE_STANDARD + 1;
pub type ADLX_AFMF_PERFORMANCE_MODE_TYPE = i32;
pub const AFMF_PERFORMANCE_MODE_AUTO: i32 = 0;
pub const AFMF_PERFORMANCE_MODE_QUALITY: i32 = AFMF_PERFORMANCE_MODE_AUTO + 1;
pub const AFMF_PERFORMANCE_MODE_PERFORMANCE: i32 = AFMF_PERFORMANCE_MODE_QUALITY + 1;
pub type ADLX_AFMF_ALGORITHM = i32;
pub const AFMF_ALGORITHM_AUTO: i32 = 0;
pub const AFMF_ALGORITHM_ENHANCED: i32 = AFMF_ALGORITHM_AUTO + 1;
pub const AFMF_ALGORITHM_STANDARD: i32 = AFMF_ALGORITHM_ENHANCED + 1;
pub type ADLX_AFMF_FAST_MOTION_RESP = i32;
pub const AFMF_RESP_REPEAT_FRAMES: i32 = 0;
pub const AFMF_RESP_BLENDED_FRAMES: i32 = 1;
pub type ADLX_VARIABLE_GRAPHICS_MEMORY_MODE = i32;
pub const VARIABLE_GRAPHICS_MEMORY_MODE_AUTO: i32 = 0;
pub const VARIABLE_GRAPHICS_MEMORY_MODE_CUSTOM: i32 = 1;
pub type ADLX_FFX_FRAME_GEN_RATIO = i32;
pub const FFX_FRAME_GEN_UNKNOWN: i32 = 0;
pub const FFX_FRAME_GEN_2X: i32 = 1;
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_RGB {
    pub gamutR: f64,
    pub gamutG: f64,
    pub gamutB: f64,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_GamutColorSpace {
    pub red: ADLX_Point,
    pub green: ADLX_Point,
    pub blue: ADLX_Point,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_GammaRamp {
    pub gamma: [u16; 256 * 3],
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_RegammaCoeff {
    pub coefficientA0: i32,
    pub coefficientA1: i32,
    pub coefficientA2: i32,
    pub coefficientA3: i32,
    pub gamma: i32,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_TimingInfo {
    pub timingFlags: i32,
    pub hTotal: i32,
    pub vTotal: i32,
    pub hDisplay: i32,
    pub vDisplay: i32,
    pub hFrontPorch: i32,
    pub vFrontPorch: i32,
    pub hSyncWidth: i32,
    pub vSyncWidth: i32,
    pub hPolarity: i32,
    pub vPolarity: i32,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_CustomResolution {
    pub resWidth: i32,
    pub resHeight: i32,
    pub refreshRate: i32,
    pub presentation: ADLX_DISPLAY_SCAN_TYPE,
    pub timingStandard: ADLX_TIMING_STANDARD,
    pub GPixelClock: i32,
    pub detailedTiming: ADLX_TimingInfo,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_IntRange {
    pub minValue: i32,
    pub maxValue: i32,
    pub step: i32,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_UINT16_RGB {
    pub red: u16,
    pub green: u16,
    pub blue: u16,
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_3DLUT_Data {
    pub data: [ADLX_UINT16_RGB; 17 * 17 * 17],
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct ADLX_LUID {
    pub lowPart: u32,
    pub highPart: i32,
}
#[repr(C)]
pub struct IADLXInterface { pub vt: *const IADLXInterfaceVtbl }
#[repr(C)]
pub struct IADLXInterfaceVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXInterface) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXInterface) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXInterface, *mut u16, *mut *mut c_void) -> i32,
}
#[repr(C)]
pub struct IADLX3DAntiLag { pub vt: *const IADLX3DAntiLagVtbl }
#[repr(C)]
pub struct IADLX3DAntiLagVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DAntiLag) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DAntiLag) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DAntiLag, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DAntiLag, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DAntiLag, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DAntiLag, bool) -> i32,
}
#[repr(C)]
pub struct IADLX3DAntiLag1 { pub vt: *const IADLX3DAntiLag1Vtbl }
#[repr(C)]
pub struct IADLX3DAntiLag1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DAntiLag1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DAntiLag1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DAntiLag1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DAntiLag1, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DAntiLag1, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DAntiLag1, bool) -> i32,
    pub GetLevel: unsafe extern "system" fn(*mut IADLX3DAntiLag1, *mut ADLX_ANTILAG_STATE) -> i32,
    pub SetLevel: unsafe extern "system" fn(*mut IADLX3DAntiLag1, ADLX_ANTILAG_STATE) -> i32,
}
#[repr(C)]
pub struct IADLX3DChill { pub vt: *const IADLX3DChillVtbl }
#[repr(C)]
pub struct IADLX3DChillVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DChill) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DChill) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DChill, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DChill, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DChill, *mut bool) -> i32,
    pub GetFPSRange: unsafe extern "system" fn(*mut IADLX3DChill, *mut ADLX_IntRange) -> i32,
    pub GetMinFPS: unsafe extern "system" fn(*mut IADLX3DChill, *mut i32) -> i32,
    pub GetMaxFPS: unsafe extern "system" fn(*mut IADLX3DChill, *mut i32) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DChill, bool) -> i32,
    pub SetMinFPS: unsafe extern "system" fn(*mut IADLX3DChill, i32) -> i32,
    pub SetMaxFPS: unsafe extern "system" fn(*mut IADLX3DChill, i32) -> i32,
}
#[repr(C)]
pub struct IADLX3DBoost { pub vt: *const IADLX3DBoostVtbl }
#[repr(C)]
pub struct IADLX3DBoostVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DBoost) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DBoost) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DBoost, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DBoost, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DBoost, *mut bool) -> i32,
    pub GetResolutionRange: unsafe extern "system" fn(*mut IADLX3DBoost, *mut ADLX_IntRange) -> i32,
    pub GetResolution: unsafe extern "system" fn(*mut IADLX3DBoost, *mut i32) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DBoost, bool) -> i32,
    pub SetResolution: unsafe extern "system" fn(*mut IADLX3DBoost, i32) -> i32,
}
#[repr(C)]
pub struct IADLX3DImageSharpening { pub vt: *const IADLX3DImageSharpeningVtbl }
#[repr(C)]
pub struct IADLX3DImageSharpeningVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DImageSharpening) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DImageSharpening) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DImageSharpening, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DImageSharpening, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DImageSharpening, *mut bool) -> i32,
    pub GetSharpnessRange: unsafe extern "system" fn(*mut IADLX3DImageSharpening, *mut ADLX_IntRange) -> i32,
    pub GetSharpness: unsafe extern "system" fn(*mut IADLX3DImageSharpening, *mut i32) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DImageSharpening, bool) -> i32,
    pub SetSharpness: unsafe extern "system" fn(*mut IADLX3DImageSharpening, i32) -> i32,
}
#[repr(C)]
pub struct IADLX3DEnhancedSync { pub vt: *const IADLX3DEnhancedSyncVtbl }
#[repr(C)]
pub struct IADLX3DEnhancedSyncVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DEnhancedSync) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DEnhancedSync) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DEnhancedSync, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DEnhancedSync, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DEnhancedSync, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DEnhancedSync, bool) -> i32,
}
#[repr(C)]
pub struct IADLX3DWaitForVerticalRefresh { pub vt: *const IADLX3DWaitForVerticalRefreshVtbl }
#[repr(C)]
pub struct IADLX3DWaitForVerticalRefreshVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh, *mut bool) -> i32,
    pub GetMode: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh, *mut ADLX_WAIT_FOR_VERTICAL_REFRESH_MODE) -> i32,
    pub SetMode: unsafe extern "system" fn(*mut IADLX3DWaitForVerticalRefresh, ADLX_WAIT_FOR_VERTICAL_REFRESH_MODE) -> i32,
}
#[repr(C)]
pub struct IADLX3DFrameRateTargetControl { pub vt: *const IADLX3DFrameRateTargetControlVtbl }
#[repr(C)]
pub struct IADLX3DFrameRateTargetControlVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, *mut bool) -> i32,
    pub GetFPSRange: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, *mut ADLX_IntRange) -> i32,
    pub GetFPS: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, *mut i32) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, bool) -> i32,
    pub SetFPS: unsafe extern "system" fn(*mut IADLX3DFrameRateTargetControl, i32) -> i32,
}
#[repr(C)]
pub struct IADLX3DAntiAliasing { pub vt: *const IADLX3DAntiAliasingVtbl }
#[repr(C)]
pub struct IADLX3DAntiAliasingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DAntiAliasing) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DAntiAliasing) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, *mut bool) -> i32,
    pub GetMode: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, *mut ADLX_ANTI_ALIASING_MODE) -> i32,
    pub GetLevel: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, *mut ADLX_ANTI_ALIASING_LEVEL) -> i32,
    pub GetMethod: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, *mut ADLX_ANTI_ALIASING_METHOD) -> i32,
    pub SetMode: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, ADLX_ANTI_ALIASING_MODE) -> i32,
    pub SetLevel: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, ADLX_ANTI_ALIASING_LEVEL) -> i32,
    pub SetMethod: unsafe extern "system" fn(*mut IADLX3DAntiAliasing, ADLX_ANTI_ALIASING_METHOD) -> i32,
}
#[repr(C)]
pub struct IADLX3DMorphologicalAntiAliasing { pub vt: *const IADLX3DMorphologicalAntiAliasingVtbl }
#[repr(C)]
pub struct IADLX3DMorphologicalAntiAliasingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DMorphologicalAntiAliasing) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DMorphologicalAntiAliasing) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DMorphologicalAntiAliasing, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DMorphologicalAntiAliasing, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DMorphologicalAntiAliasing, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DMorphologicalAntiAliasing, bool) -> i32,
}
#[repr(C)]
pub struct IADLX3DAnisotropicFiltering { pub vt: *const IADLX3DAnisotropicFilteringVtbl }
#[repr(C)]
pub struct IADLX3DAnisotropicFilteringVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering, *mut bool) -> i32,
    pub GetLevel: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering, *mut ADLX_ANISOTROPIC_FILTERING_LEVEL) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering, bool) -> i32,
    pub SetLevel: unsafe extern "system" fn(*mut IADLX3DAnisotropicFiltering, ADLX_ANISOTROPIC_FILTERING_LEVEL) -> i32,
}
#[repr(C)]
pub struct IADLX3DTessellation { pub vt: *const IADLX3DTessellationVtbl }
#[repr(C)]
pub struct IADLX3DTessellationVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DTessellation) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DTessellation) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DTessellation, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DTessellation, *mut bool) -> i32,
    pub GetMode: unsafe extern "system" fn(*mut IADLX3DTessellation, *mut ADLX_TESSELLATION_MODE) -> i32,
    pub GetLevel: unsafe extern "system" fn(*mut IADLX3DTessellation, *mut ADLX_TESSELLATION_LEVEL) -> i32,
    pub SetMode: unsafe extern "system" fn(*mut IADLX3DTessellation, ADLX_TESSELLATION_MODE) -> i32,
    pub SetLevel: unsafe extern "system" fn(*mut IADLX3DTessellation, ADLX_TESSELLATION_LEVEL) -> i32,
}
#[repr(C)]
pub struct IADLX3DRadeonSuperResolution { pub vt: *const IADLX3DRadeonSuperResolutionVtbl }
#[repr(C)]
pub struct IADLX3DRadeonSuperResolutionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, bool) -> i32,
    pub GetSharpnessRange: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, *mut ADLX_IntRange) -> i32,
    pub GetSharpness: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, *mut i32) -> i32,
    pub SetSharpness: unsafe extern "system" fn(*mut IADLX3DRadeonSuperResolution, i32) -> i32,
}
#[repr(C)]
pub struct IADLX3DResetShaderCache { pub vt: *const IADLX3DResetShaderCacheVtbl }
#[repr(C)]
pub struct IADLX3DResetShaderCacheVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DResetShaderCache) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DResetShaderCache) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DResetShaderCache, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DResetShaderCache, *mut bool) -> i32,
    pub ResetShaderCache: unsafe extern "system" fn(*mut IADLX3DResetShaderCache) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent { pub vt: *const IADLX3DSettingsChangedEventVtbl }
#[repr(C)]
pub struct IADLX3DSettingsChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent, *mut *mut IADLXGPU) -> i32,
    pub IsAntiLagChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsChillChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsBoostChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsImageSharpeningChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsEnhancedSyncChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsWaitForVerticalRefreshChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsFrameRateTargetControlChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsMorphologicalAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsAnisotropicFilteringChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsTessellationModeChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsRadeonSuperResolutionChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
    pub IsResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLX3DSettingsChangedListener { pub vt: *const IADLX3DSettingsChangedListenerVtbl }
#[repr(C)]
pub struct IADLX3DSettingsChangedListenerVtbl {
    pub On3DSettingsChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedListener, *mut IADLX3DSettingsChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLX3DSettingsChangedHandling { pub vt: *const IADLX3DSettingsChangedHandlingVtbl }
#[repr(C)]
pub struct IADLX3DSettingsChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub Add3DSettingsEventListener: unsafe extern "system" fn(*mut IADLX3DSettingsChangedHandling, *mut IADLX3DSettingsChangedListener) -> i32,
    pub Remove3DSettingsEventListener: unsafe extern "system" fn(*mut IADLX3DSettingsChangedHandling, *mut IADLX3DSettingsChangedListener) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsServices { pub vt: *const IADLX3DSettingsServicesVtbl }
#[repr(C)]
pub struct IADLX3DSettingsServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetAntiLag: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DAntiLag) -> i32,
    pub GetChill: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DChill) -> i32,
    pub GetBoost: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DBoost) -> i32,
    pub GetImageSharpening: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DImageSharpening) -> i32,
    pub GetEnhancedSync: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DEnhancedSync) -> i32,
    pub GetWaitForVerticalRefresh: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DWaitForVerticalRefresh) -> i32,
    pub GetFrameRateTargetControl: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DFrameRateTargetControl) -> i32,
    pub GetAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DAntiAliasing) -> i32,
    pub GetMorphologicalAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DMorphologicalAntiAliasing) -> i32,
    pub GetAnisotropicFiltering: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DAnisotropicFiltering) -> i32,
    pub GetTessellation: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DTessellation) -> i32,
    pub GetRadeonSuperResolution: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut *mut IADLX3DRadeonSuperResolution) -> i32,
    pub GetResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut IADLXGPU, *mut *mut IADLX3DResetShaderCache) -> i32,
    pub Get3DSettingsChangedHandling: unsafe extern "system" fn(*mut IADLX3DSettingsServices, *mut *mut IADLX3DSettingsChangedHandling) -> i32,
}
#[repr(C)]
pub struct IADLX3DAMDFluidMotionFrames { pub vt: *const IADLX3DAMDFluidMotionFramesVtbl }
#[repr(C)]
pub struct IADLX3DAMDFluidMotionFramesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames, bool) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsServices1 { pub vt: *const IADLX3DSettingsServices1Vtbl }
#[repr(C)]
pub struct IADLX3DSettingsServices1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsServices1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsServices1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut u16, *mut *mut c_void) -> i32,
    pub GetAntiLag: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DAntiLag) -> i32,
    pub GetChill: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DChill) -> i32,
    pub GetBoost: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DBoost) -> i32,
    pub GetImageSharpening: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DImageSharpening) -> i32,
    pub GetEnhancedSync: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DEnhancedSync) -> i32,
    pub GetWaitForVerticalRefresh: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DWaitForVerticalRefresh) -> i32,
    pub GetFrameRateTargetControl: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DFrameRateTargetControl) -> i32,
    pub GetAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DAntiAliasing) -> i32,
    pub GetMorphologicalAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DMorphologicalAntiAliasing) -> i32,
    pub GetAnisotropicFiltering: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DAnisotropicFiltering) -> i32,
    pub GetTessellation: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DTessellation) -> i32,
    pub GetRadeonSuperResolution: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut *mut IADLX3DRadeonSuperResolution) -> i32,
    pub GetResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut IADLXGPU, *mut *mut IADLX3DResetShaderCache) -> i32,
    pub Get3DSettingsChangedHandling: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut *mut IADLX3DSettingsChangedHandling) -> i32,
    pub GetAMDFluidMotionFrames: unsafe extern "system" fn(*mut IADLX3DSettingsServices1, *mut *mut IADLX3DAMDFluidMotionFrames) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent1 { pub vt: *const IADLX3DSettingsChangedEvent1Vtbl }
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1, *mut *mut IADLXGPU) -> i32,
    pub IsAntiLagChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsChillChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsBoostChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsImageSharpeningChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsEnhancedSyncChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsWaitForVerticalRefreshChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsFrameRateTargetControlChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsMorphologicalAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsAnisotropicFilteringChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsTessellationModeChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsRadeonSuperResolutionChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
    pub IsAMDFluidMotionFramesChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent1) -> bool,
}
#[repr(C)]
pub struct IADLX3DImageSharpenDesktop { pub vt: *const IADLX3DImageSharpenDesktopVtbl }
#[repr(C)]
pub struct IADLX3DImageSharpenDesktopVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DImageSharpenDesktop) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DImageSharpenDesktop) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DImageSharpenDesktop, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DImageSharpenDesktop, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DImageSharpenDesktop, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DImageSharpenDesktop, bool) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsServices2 { pub vt: *const IADLX3DSettingsServices2Vtbl }
#[repr(C)]
pub struct IADLX3DSettingsServices2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsServices2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsServices2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut u16, *mut *mut c_void) -> i32,
    pub GetAntiLag: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DAntiLag) -> i32,
    pub GetChill: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DChill) -> i32,
    pub GetBoost: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DBoost) -> i32,
    pub GetImageSharpening: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DImageSharpening) -> i32,
    pub GetEnhancedSync: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DEnhancedSync) -> i32,
    pub GetWaitForVerticalRefresh: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DWaitForVerticalRefresh) -> i32,
    pub GetFrameRateTargetControl: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DFrameRateTargetControl) -> i32,
    pub GetAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DAntiAliasing) -> i32,
    pub GetMorphologicalAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DMorphologicalAntiAliasing) -> i32,
    pub GetAnisotropicFiltering: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DAnisotropicFiltering) -> i32,
    pub GetTessellation: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DTessellation) -> i32,
    pub GetRadeonSuperResolution: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut *mut IADLX3DRadeonSuperResolution) -> i32,
    pub GetResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DResetShaderCache) -> i32,
    pub Get3DSettingsChangedHandling: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut *mut IADLX3DSettingsChangedHandling) -> i32,
    pub GetAMDFluidMotionFrames: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut *mut IADLX3DAMDFluidMotionFrames) -> i32,
    pub GetImageSharpenDesktop: unsafe extern "system" fn(*mut IADLX3DSettingsServices2, *mut IADLXGPU, *mut *mut IADLX3DImageSharpenDesktop) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent2 { pub vt: *const IADLX3DSettingsChangedEvent2Vtbl }
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2, *mut *mut IADLXGPU) -> i32,
    pub IsAntiLagChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsChillChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsBoostChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsImageSharpeningChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsEnhancedSyncChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsWaitForVerticalRefreshChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsFrameRateTargetControlChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsMorphologicalAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsAnisotropicFilteringChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsTessellationModeChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsRadeonSuperResolutionChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsAMDFluidMotionFramesChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
    pub IsImageSharpenDesktopChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent2) -> bool,
}
#[repr(C)]
pub struct IADLX3DAMDFluidMotionFrames1 { pub vt: *const IADLX3DAMDFluidMotionFrames1Vtbl }
#[repr(C)]
pub struct IADLX3DAMDFluidMotionFrames1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, bool) -> i32,
    pub IsSupportedAlgorithm: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut bool) -> i32,
    pub GetAlgorithm: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut ADLX_AFMF_ALGORITHM) -> i32,
    pub SetAlgorithm: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, ADLX_AFMF_ALGORITHM) -> i32,
    pub GetSearchMode: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut ADLX_AFMF_SEARCH_MODE_TYPE) -> i32,
    pub SetSearchMode: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, ADLX_AFMF_SEARCH_MODE_TYPE) -> i32,
    pub GetPerformanceMode: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut ADLX_AFMF_PERFORMANCE_MODE_TYPE) -> i32,
    pub SetPerformanceMode: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, ADLX_AFMF_PERFORMANCE_MODE_TYPE) -> i32,
    pub GetFastMotionResponse: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, *mut ADLX_AFMF_FAST_MOTION_RESP) -> i32,
    pub SetFastMotionResponse: unsafe extern "system" fn(*mut IADLX3DAMDFluidMotionFrames1, ADLX_AFMF_FAST_MOTION_RESP) -> i32,
}
#[repr(C)]
pub struct IADLX3DFidelityFXSuperResolution { pub vt: *const IADLX3DFidelityFXSuperResolutionVtbl }
#[repr(C)]
pub struct IADLX3DFidelityFXSuperResolutionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DFidelityFXSuperResolution) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DFidelityFXSuperResolution) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DFidelityFXSuperResolution, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DFidelityFXSuperResolution, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DFidelityFXSuperResolution, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DFidelityFXSuperResolution, bool) -> i32,
}
#[repr(C)]
pub struct IADLX3DFidelityFXFrameGenUpgradeRatioOption { pub vt: *const IADLX3DFidelityFXFrameGenUpgradeRatioOptionVtbl }
#[repr(C)]
pub struct IADLX3DFidelityFXFrameGenUpgradeRatioOptionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOption) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOption) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOption, *mut u16, *mut *mut c_void) -> i32,
    pub Ratio: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOption, *mut ADLX_FFX_FRAME_GEN_RATIO) -> i32,
}
#[repr(C)]
pub struct IADLX3DFidelityFXFrameGenUpgradeRatioOptionList { pub vt: *const IADLX3DFidelityFXFrameGenUpgradeRatioOptionListVtbl }
#[repr(C)]
pub struct IADLX3DFidelityFXFrameGenUpgradeRatioOptionListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList, *mut IADLXInterface) -> i32,
    pub At_OptionList: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList, u32, *mut *mut IADLX3DFidelityFXFrameGenUpgradeRatioOption) -> i32,
    pub Add_Back_OptionList: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList, *mut IADLX3DFidelityFXFrameGenUpgradeRatioOption) -> i32,
}
#[repr(C)]
pub struct IADLX3DFidelityFXFrameGenUpgrade { pub vt: *const IADLX3DFidelityFXFrameGenUpgradeVtbl }
#[repr(C)]
pub struct IADLX3DFidelityFXFrameGenUpgradeVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, *mut u16, *mut *mut c_void) -> i32,
    pub GetAvailableRatios: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, *mut *mut IADLX3DFidelityFXFrameGenUpgradeRatioOptionList) -> i32,
    pub GetRatio: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, *mut ADLX_FFX_FRAME_GEN_RATIO) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, bool) -> i32,
    pub SetRatio: unsafe extern "system" fn(*mut IADLX3DFidelityFXFrameGenUpgrade, ADLX_FFX_FRAME_GEN_RATIO) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsServices3 { pub vt: *const IADLX3DSettingsServices3Vtbl }
#[repr(C)]
pub struct IADLX3DSettingsServices3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsServices3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsServices3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut u16, *mut *mut c_void) -> i32,
    pub GetAntiLag: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DAntiLag) -> i32,
    pub GetChill: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DChill) -> i32,
    pub GetBoost: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DBoost) -> i32,
    pub GetImageSharpening: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DImageSharpening) -> i32,
    pub GetEnhancedSync: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DEnhancedSync) -> i32,
    pub GetWaitForVerticalRefresh: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DWaitForVerticalRefresh) -> i32,
    pub GetFrameRateTargetControl: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DFrameRateTargetControl) -> i32,
    pub GetAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DAntiAliasing) -> i32,
    pub GetMorphologicalAntiAliasing: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DMorphologicalAntiAliasing) -> i32,
    pub GetAnisotropicFiltering: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DAnisotropicFiltering) -> i32,
    pub GetTessellation: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DTessellation) -> i32,
    pub GetRadeonSuperResolution: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut *mut IADLX3DRadeonSuperResolution) -> i32,
    pub GetResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DResetShaderCache) -> i32,
    pub Get3DSettingsChangedHandling: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut *mut IADLX3DSettingsChangedHandling) -> i32,
    pub GetAMDFluidMotionFrames: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut *mut IADLX3DAMDFluidMotionFrames) -> i32,
    pub GetImageSharpenDesktop: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DImageSharpenDesktop) -> i32,
    pub GetFidelityFXSuperResolution: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DFidelityFXSuperResolution) -> i32,
    pub GetFidelityFXFrameGenUpgrade: unsafe extern "system" fn(*mut IADLX3DSettingsServices3, *mut IADLXGPU, *mut *mut IADLX3DFidelityFXFrameGenUpgrade) -> i32,
}
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent3 { pub vt: *const IADLX3DSettingsChangedEvent3Vtbl }
#[repr(C)]
pub struct IADLX3DSettingsChangedEvent3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3, *mut *mut IADLXGPU) -> i32,
    pub IsAntiLagChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsChillChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsBoostChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsImageSharpeningChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsEnhancedSyncChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsWaitForVerticalRefreshChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsFrameRateTargetControlChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsMorphologicalAntiAliasingChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsAnisotropicFilteringChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsTessellationModeChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsRadeonSuperResolutionChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsResetShaderCache: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsAMDFluidMotionFramesChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsImageSharpenDesktopChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsFidelityFXSuperResolutionChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
    pub IsFidelityFXFrameGenUpgradeChanged: unsafe extern "system" fn(*mut IADLX3DSettingsChangedEvent3) -> bool,
}
#[repr(C)]
pub struct IADLXApplication { pub vt: *const IADLXApplicationVtbl }
#[repr(C)]
pub struct IADLXApplicationVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXApplication) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXApplication) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXApplication, *mut u16, *mut *mut c_void) -> i32,
    pub ProcessID: unsafe extern "system" fn(*mut IADLXApplication, *mut u32) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXApplication, *mut *mut u16) -> i32,
    pub FullPath: unsafe extern "system" fn(*mut IADLXApplication, *mut *mut u16) -> i32,
    pub GPUDependencyType: unsafe extern "system" fn(*mut IADLXApplication, *mut ADLX_APP_GPU_DEPENDENCY) -> i32,
}
#[repr(C)]
pub struct IADLXApplicationList { pub vt: *const IADLXApplicationListVtbl }
#[repr(C)]
pub struct IADLXApplicationListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXApplicationList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXApplicationList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXApplicationList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXApplicationList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXApplicationList) -> u8,
    pub Begin: unsafe extern "system" fn(*mut IADLXApplicationList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXApplicationList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXApplicationList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXApplicationList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXApplicationList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXApplicationList, *mut IADLXInterface) -> i32,
    pub At_ApplicationList: unsafe extern "system" fn(*mut IADLXApplicationList, u32, *mut *mut IADLXApplication) -> i32,
    pub Add_Back_ApplicationList: unsafe extern "system" fn(*mut IADLXApplicationList, *mut IADLXApplication) -> i32,
}
#[repr(C)]
pub struct IADLXGPUAppsListEventListener { pub vt: *const IADLXGPUAppsListEventListenerVtbl }
#[repr(C)]
pub struct IADLXGPUAppsListEventListenerVtbl {
    pub OnGPUAppsListChanged: unsafe extern "system" fn(*mut IADLXGPUAppsListEventListener, *mut IADLXGPU2, *mut IADLXApplicationList) -> bool,
}
#[repr(C)]
pub struct IADLXGPUAppsListChangedHandling { pub vt: *const IADLXGPUAppsListChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXGPUAppsListChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUAppsListChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUAppsListChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUAppsListChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddGPUAppsListEventListener: unsafe extern "system" fn(*mut IADLXGPUAppsListChangedHandling, *mut IADLXGPUAppsListEventListener) -> i32,
    pub RemoveGPUAppsListEventListener: unsafe extern "system" fn(*mut IADLXGPUAppsListChangedHandling, *mut IADLXGPUAppsListEventListener) -> i32,
}
#[repr(C)]
pub struct IADLXChangedEvent { pub vt: *const IADLXChangedEventVtbl }
#[repr(C)]
pub struct IADLXChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXChangedEvent) -> ADLX_SYNC_ORIGIN,
}
#[repr(C)]
pub struct IADLXList { pub vt: *const IADLXListVtbl }
#[repr(C)]
pub struct IADLXListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXList, *mut IADLXInterface) -> i32,
}
#[repr(C)]
pub struct IADLXDesktop { pub vt: *const IADLXDesktopVtbl }
#[repr(C)]
pub struct IADLXDesktopVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDesktop) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDesktop) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDesktop, *mut u16, *mut *mut c_void) -> i32,
    pub Orientation: unsafe extern "system" fn(*mut IADLXDesktop, *mut ADLX_ORIENTATION) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXDesktop, *mut i32, *mut i32) -> i32,
    pub TopLeft: unsafe extern "system" fn(*mut IADLXDesktop, *mut ADLX_Point) -> i32,
    pub Type: unsafe extern "system" fn(*mut IADLXDesktop, *mut ADLX_DESKTOP_TYPE) -> i32,
    pub GetNumberOfDisplays: unsafe extern "system" fn(*mut IADLXDesktop, *mut u32) -> i32,
    pub GetDisplays: unsafe extern "system" fn(*mut IADLXDesktop, *mut *mut IADLXDisplayList) -> i32,
}
#[repr(C)]
pub struct IADLXEyefinityDesktop { pub vt: *const IADLXEyefinityDesktopVtbl }
#[repr(C)]
pub struct IADLXEyefinityDesktopVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXEyefinityDesktop) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXEyefinityDesktop) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXEyefinityDesktop, *mut u16, *mut *mut c_void) -> i32,
    pub GridSize: unsafe extern "system" fn(*mut IADLXEyefinityDesktop, *mut u32, *mut u32) -> i32,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXEyefinityDesktop, u32, u32, *mut *mut IADLXDisplay) -> i32,
    pub DisplayOrientation: unsafe extern "system" fn(*mut IADLXEyefinityDesktop, u32, u32, *mut ADLX_ORIENTATION) -> i32,
    pub DisplaySize: unsafe extern "system" fn(*mut IADLXEyefinityDesktop, u32, u32, *mut i32, *mut i32) -> i32,
    pub DisplayTopLeft: unsafe extern "system" fn(*mut IADLXEyefinityDesktop, u32, u32, *mut ADLX_Point) -> i32,
}
#[repr(C)]
pub struct IADLXDesktopList { pub vt: *const IADLXDesktopListVtbl }
#[repr(C)]
pub struct IADLXDesktopListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDesktopList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDesktopList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDesktopList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXDesktopList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXDesktopList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXDesktopList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXDesktopList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXDesktopList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXDesktopList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXDesktopList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXDesktopList, *mut IADLXInterface) -> i32,
    pub At_DesktopList: unsafe extern "system" fn(*mut IADLXDesktopList, u32, *mut *mut IADLXDesktop) -> i32,
    pub Add_Back_DesktopList: unsafe extern "system" fn(*mut IADLXDesktopList, *mut IADLXDesktop) -> i32,
}
#[repr(C)]
pub struct IADLXDesktopListChangedListener { pub vt: *const IADLXDesktopListChangedListenerVtbl }
#[repr(C)]
pub struct IADLXDesktopListChangedListenerVtbl {
    pub OnDesktopListChanged: unsafe extern "system" fn(*mut IADLXDesktopListChangedListener, *mut IADLXDesktopList) -> bool,
}
#[repr(C)]
pub struct IADLXDesktopChangedHandling { pub vt: *const IADLXDesktopChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXDesktopChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDesktopChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDesktopChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDesktopChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddDesktopListEventListener: unsafe extern "system" fn(*mut IADLXDesktopChangedHandling, *mut IADLXDesktopListChangedListener) -> i32,
    pub RemoveDesktopListEventListener: unsafe extern "system" fn(*mut IADLXDesktopChangedHandling, *mut IADLXDesktopListChangedListener) -> i32,
}
#[repr(C)]
pub struct IADLXSimpleEyefinity { pub vt: *const IADLXSimpleEyefinityVtbl }
#[repr(C)]
pub struct IADLXSimpleEyefinityVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSimpleEyefinity) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSimpleEyefinity) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSimpleEyefinity, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXSimpleEyefinity, *mut bool) -> i32,
    pub Create: unsafe extern "system" fn(*mut IADLXSimpleEyefinity, *mut *mut IADLXEyefinityDesktop) -> i32,
    pub DestroyAll: unsafe extern "system" fn(*mut IADLXSimpleEyefinity) -> i32,
    pub Destroy: unsafe extern "system" fn(*mut IADLXSimpleEyefinity, *mut IADLXEyefinityDesktop) -> i32,
}
#[repr(C)]
pub struct IADLXDesktopServices { pub vt: *const IADLXDesktopServicesVtbl }
#[repr(C)]
pub struct IADLXDesktopServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDesktopServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDesktopServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDesktopServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetNumberOfDesktops: unsafe extern "system" fn(*mut IADLXDesktopServices, *mut u32) -> i32,
    pub GetDesktops: unsafe extern "system" fn(*mut IADLXDesktopServices, *mut *mut IADLXDesktopList) -> i32,
    pub GetDesktopChangedHandling: unsafe extern "system" fn(*mut IADLXDesktopServices, *mut *mut IADLXDesktopChangedHandling) -> i32,
    pub GetSimpleEyefinity: unsafe extern "system" fn(*mut IADLXDesktopServices, *mut *mut IADLXSimpleEyefinity) -> i32,
}
#[repr(C)]
pub struct IADLXDisplay3DLUT { pub vt: *const IADLXDisplay3DLUTVtbl }
#[repr(C)]
pub struct IADLXDisplay3DLUTVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplay3DLUT) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplay3DLUT) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedSCE: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub IsSupportedSCEVividGaming: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub IsCurrentSCEDisabled: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub IsCurrentSCEVividGaming: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub SetSCEDisabled: unsafe extern "system" fn(*mut IADLXDisplay3DLUT) -> i32,
    pub SetSCEVividGaming: unsafe extern "system" fn(*mut IADLXDisplay3DLUT) -> i32,
    pub IsSupportedSCEDynamicContrast: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub IsCurrentSCEDynamicContrast: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub GetSCEDynamicContrastRange: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut ADLX_IntRange) -> i32,
    pub GetSCEDynamicContrast: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut i32) -> i32,
    pub SetSCEDynamicContrast: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, i32) -> i32,
    pub IsSupportedUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut bool) -> i32,
    pub ClearUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT) -> i32,
    pub GetSDRUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut ADLX_3DLUT_TRANSFER_FUNCTION, *mut ADLX_3DLUT_COLORSPACE, *mut i32, *mut ADLX_3DLUT_Data) -> i32,
    pub SetSDRUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, ADLX_3DLUT_TRANSFER_FUNCTION, ADLX_3DLUT_COLORSPACE, i32, *mut ADLX_3DLUT_Data) -> i32,
    pub GetHDRUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut ADLX_3DLUT_TRANSFER_FUNCTION, *mut ADLX_3DLUT_COLORSPACE, *mut i32, *mut ADLX_3DLUT_Data) -> i32,
    pub SetHDRUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, ADLX_3DLUT_TRANSFER_FUNCTION, ADLX_3DLUT_COLORSPACE, i32, *mut ADLX_3DLUT_Data) -> i32,
    pub GetAllUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, *mut ADLX_3DLUT_TRANSFER_FUNCTION, *mut ADLX_3DLUT_COLORSPACE, *mut i32, *mut ADLX_3DLUT_Data) -> i32,
    pub SetAllUser3DLUT: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, ADLX_3DLUT_TRANSFER_FUNCTION, ADLX_3DLUT_COLORSPACE, i32, *mut ADLX_3DLUT_Data) -> i32,
    pub GetUser3DLUTIndex: unsafe extern "system" fn(*mut IADLXDisplay3DLUT, i32, *mut ADLX_UINT16_RGB, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayGamma { pub vt: *const IADLXDisplayGammaVtbl }
#[repr(C)]
pub struct IADLXDisplayGammaVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut u16, *mut *mut c_void) -> i32,
    pub IsCurrentReGammaRamp: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentDeGammaRamp: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentRegammaCoefficient: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub GetGammaRamp: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut ADLX_GammaRamp) -> i32,
    pub GetGammaCoefficient: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut ADLX_RegammaCoeff) -> i32,
    pub IsSupportedReGammaSRGB: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsSupportedReGammaBT709: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsSupportedReGammaPQ: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsSupportedReGammaPQ2084Interim: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsSupportedReGamma36: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentReGammaSRGB: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentReGammaBT709: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentReGammaPQ: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentReGammaPQ2084Interim: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub IsCurrentReGamma36: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut bool) -> i32,
    pub SetReGammaSRGB: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub SetReGammaBT709: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub SetReGammaPQ: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub SetReGammaPQ2084Interim: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub SetReGamma36: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
    pub SetReGammaCoefficient: unsafe extern "system" fn(*mut IADLXDisplayGamma, ADLX_RegammaCoeff) -> i32,
    pub SetDeGammaRamp_Memory: unsafe extern "system" fn(*mut IADLXDisplayGamma, ADLX_GammaRamp) -> i32,
    pub SetDeGammaRamp_File: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut c_char) -> i32,
    pub SetReGammaRamp_Memory: unsafe extern "system" fn(*mut IADLXDisplayGamma, ADLX_GammaRamp) -> i32,
    pub SetReGammaRamp_File: unsafe extern "system" fn(*mut IADLXDisplayGamma, *mut c_char) -> i32,
    pub ResetGammaRamp: unsafe extern "system" fn(*mut IADLXDisplayGamma) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayGamut { pub vt: *const IADLXDisplayGamutVtbl }
#[repr(C)]
pub struct IADLXDisplayGamutVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayGamut) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayGamut) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedCCIR709ColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupportedCCIR601ColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupportedAdobeRgbColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupportedCIERgbColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupportedCCIR2020ColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupportedCustomColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupported5000kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupported6500kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupported7500kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupported9300kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsSupportedCustomWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrent5000kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrent6500kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrent7500kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrent9300kWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrentCustomWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub GetWhitePoint: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut ADLX_Point) -> i32,
    pub IsCurrentCCIR709ColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrentCCIR601ColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrentAdobeRgbColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrentCIERgbColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrentCCIR2020ColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub IsCurrentCustomColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut bool) -> i32,
    pub GetGamutColorSpace: unsafe extern "system" fn(*mut IADLXDisplayGamut, *mut ADLX_GamutColorSpace) -> i32,
    pub SetGamut_CW_CG: unsafe extern "system" fn(*mut IADLXDisplayGamut, ADLX_RGB, ADLX_GamutColorSpace) -> i32,
    pub SetGamut_PW_CG: unsafe extern "system" fn(*mut IADLXDisplayGamut, ADLX_WHITE_POINT, ADLX_GamutColorSpace) -> i32,
    pub SetGamut_CW_PG: unsafe extern "system" fn(*mut IADLXDisplayGamut, ADLX_RGB, ADLX_GAMUT_SPACE) -> i32,
    pub SetGamut_PW_PG: unsafe extern "system" fn(*mut IADLXDisplayGamut, ADLX_WHITE_POINT, ADLX_GAMUT_SPACE) -> i32,
}
#[repr(C)]
pub struct IADLXDisplay { pub vt: *const IADLXDisplayVtbl }
#[repr(C)]
pub struct IADLXDisplayVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplay) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplay) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplay, *mut u16, *mut *mut c_void) -> i32,
    pub ManufacturerID: unsafe extern "system" fn(*mut IADLXDisplay, *mut u32) -> i32,
    pub DisplayType: unsafe extern "system" fn(*mut IADLXDisplay, *mut ADLX_DISPLAY_TYPE) -> i32,
    pub ConnectorType: unsafe extern "system" fn(*mut IADLXDisplay, *mut ADLX_DISPLAY_CONNECTOR_TYPE) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXDisplay, *mut *mut c_char) -> i32,
    pub EDID: unsafe extern "system" fn(*mut IADLXDisplay, *mut *mut c_char) -> i32,
    pub NativeResolution: unsafe extern "system" fn(*mut IADLXDisplay, *mut i32, *mut i32) -> i32,
    pub RefreshRate: unsafe extern "system" fn(*mut IADLXDisplay, *mut f64) -> i32,
    pub PixelClock: unsafe extern "system" fn(*mut IADLXDisplay, *mut u32) -> i32,
    pub ScanType: unsafe extern "system" fn(*mut IADLXDisplay, *mut ADLX_DISPLAY_SCAN_TYPE) -> i32,
    pub GetGPU: unsafe extern "system" fn(*mut IADLXDisplay, *mut *mut IADLXGPU) -> i32,
    pub UniqueId: unsafe extern "system" fn(*mut IADLXDisplay, *mut usize) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayList { pub vt: *const IADLXDisplayListVtbl }
#[repr(C)]
pub struct IADLXDisplayListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXDisplayList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXDisplayList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXDisplayList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXDisplayList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXDisplayList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXDisplayList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXDisplayList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXDisplayList, *mut IADLXInterface) -> i32,
    pub At_DisplayList: unsafe extern "system" fn(*mut IADLXDisplayList, u32, *mut *mut IADLXDisplay) -> i32,
    pub Add_Back_DisplayList: unsafe extern "system" fn(*mut IADLXDisplayList, *mut IADLXDisplay) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayListChangedListener { pub vt: *const IADLXDisplayListChangedListenerVtbl }
#[repr(C)]
pub struct IADLXDisplayListChangedListenerVtbl {
    pub OnDisplayListChanged: unsafe extern "system" fn(*mut IADLXDisplayListChangedListener, *mut IADLXDisplayList) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayGamutChangedEvent { pub vt: *const IADLXDisplayGamutChangedEventVtbl }
#[repr(C)]
pub struct IADLXDisplayGamutChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent, *mut *mut IADLXDisplay) -> i32,
    pub IsWhitePointChanged: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent) -> bool,
    pub IsColorSpaceChanged: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayGamutChangedListener { pub vt: *const IADLXDisplayGamutChangedListenerVtbl }
#[repr(C)]
pub struct IADLXDisplayGamutChangedListenerVtbl {
    pub OnDisplayGamutChanged: unsafe extern "system" fn(*mut IADLXDisplayGamutChangedListener, *mut IADLXDisplayGamutChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayGammaChangedEvent { pub vt: *const IADLXDisplayGammaChangedEventVtbl }
#[repr(C)]
pub struct IADLXDisplayGammaChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent, *mut *mut IADLXDisplay) -> i32,
    pub IsGammaRampChanged: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> bool,
    pub IsGammaCoefficientChanged: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> bool,
    pub IsReGammaChanged: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> bool,
    pub IsDeGammaChanged: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayGammaChangedListener { pub vt: *const IADLXDisplayGammaChangedListenerVtbl }
#[repr(C)]
pub struct IADLXDisplayGammaChangedListenerVtbl {
    pub OnDisplayGammaChanged: unsafe extern "system" fn(*mut IADLXDisplayGammaChangedListener, *mut IADLXDisplayGammaChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplay3DLUTChangedEvent { pub vt: *const IADLXDisplay3DLUTChangedEventVtbl }
#[repr(C)]
pub struct IADLXDisplay3DLUTChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent, *mut *mut IADLXDisplay) -> i32,
    pub IsSCEChanged: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent) -> bool,
    pub IsCustom3DLUTChanged: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplay3DLUTChangedListener { pub vt: *const IADLXDisplay3DLUTChangedListenerVtbl }
#[repr(C)]
pub struct IADLXDisplay3DLUTChangedListenerVtbl {
    pub OnDisplay3DLUTChanged: unsafe extern "system" fn(*mut IADLXDisplay3DLUTChangedListener, *mut IADLXDisplay3DLUTChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent { pub vt: *const IADLXDisplaySettingsChangedEventVtbl }
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent, *mut *mut IADLXDisplay) -> i32,
    pub IsFreeSyncChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsVSRChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsGPUScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsScalingModeChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsIntegerScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsColorDepthChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsPixelFormatChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsHDCPChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsCustomColorHueChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsCustomColorSaturationChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsCustomColorBrightnessChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsCustomColorTemperatureChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsCustomColorContrastChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsCustomResolutionChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
    pub IsVariBrightChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplaySettingsChangedListener { pub vt: *const IADLXDisplaySettingsChangedListenerVtbl }
#[repr(C)]
pub struct IADLXDisplaySettingsChangedListenerVtbl {
    pub OnDisplaySettingsChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedListener, *mut IADLXDisplaySettingsChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayChangedHandling { pub vt: *const IADLXDisplayChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXDisplayChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddDisplayListEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplayListChangedListener) -> i32,
    pub RemoveDisplayListEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplayListChangedListener) -> i32,
    pub AddDisplayGamutEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplayGamutChangedListener) -> i32,
    pub RemoveDisplayGamutEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplayGamutChangedListener) -> i32,
    pub AddDisplayGammaEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplayGammaChangedListener) -> i32,
    pub RemoveDisplayGammaEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplayGammaChangedListener) -> i32,
    pub AddDisplay3DLUTEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplay3DLUTChangedListener) -> i32,
    pub RemoveDisplay3DLUTEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplay3DLUTChangedListener) -> i32,
    pub AddDisplaySettingsEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplaySettingsChangedListener) -> i32,
    pub RemoveDisplaySettingsEventListener: unsafe extern "system" fn(*mut IADLXDisplayChangedHandling, *mut IADLXDisplaySettingsChangedListener) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayServices { pub vt: *const IADLXDisplayServicesVtbl }
#[repr(C)]
pub struct IADLXDisplayServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetNumberOfDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut u32) -> i32,
    pub GetDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut *mut IADLXDisplayList) -> i32,
    pub Get3DLUT: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplay3DLUT) -> i32,
    pub GetGamut: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayGamut) -> i32,
    pub GetGamma: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayGamma) -> i32,
    pub GetDisplayChangedHandling: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut *mut IADLXDisplayChangedHandling) -> i32,
    pub GetFreeSync: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayFreeSync) -> i32,
    pub GetVirtualSuperResolution: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayVSR) -> i32,
    pub GetGPUScaling: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayGPUScaling) -> i32,
    pub GetScalingMode: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayScalingMode) -> i32,
    pub GetIntegerScaling: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayIntegerScaling) -> i32,
    pub GetColorDepth: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayColorDepth) -> i32,
    pub GetPixelFormat: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayPixelFormat) -> i32,
    pub GetCustomColor: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomColor) -> i32,
    pub GetHDCP: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayHDCP) -> i32,
    pub GetCustomResolution: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomResolution) -> i32,
    pub GetVariBright: unsafe extern "system" fn(*mut IADLXDisplayServices, *mut IADLXDisplay, *mut *mut IADLXDisplayVariBright) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayServices1 { pub vt: *const IADLXDisplayServices1Vtbl }
#[repr(C)]
pub struct IADLXDisplayServices1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayServices1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayServices1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut u16, *mut *mut c_void) -> i32,
    pub GetNumberOfDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut u32) -> i32,
    pub GetDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut *mut IADLXDisplayList) -> i32,
    pub Get3DLUT: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplay3DLUT) -> i32,
    pub GetGamut: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayGamut) -> i32,
    pub GetGamma: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayGamma) -> i32,
    pub GetDisplayChangedHandling: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut *mut IADLXDisplayChangedHandling) -> i32,
    pub GetFreeSync: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayFreeSync) -> i32,
    pub GetVirtualSuperResolution: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayVSR) -> i32,
    pub GetGPUScaling: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayGPUScaling) -> i32,
    pub GetScalingMode: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayScalingMode) -> i32,
    pub GetIntegerScaling: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayIntegerScaling) -> i32,
    pub GetColorDepth: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayColorDepth) -> i32,
    pub GetPixelFormat: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayPixelFormat) -> i32,
    pub GetCustomColor: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomColor) -> i32,
    pub GetHDCP: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayHDCP) -> i32,
    pub GetCustomResolution: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomResolution) -> i32,
    pub GetVariBright: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayVariBright) -> i32,
    pub GetDisplayBlanking: unsafe extern "system" fn(*mut IADLXDisplayServices1, *mut IADLXDisplay, *mut *mut IADLXDisplayBlanking) -> i32,
}
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent1 { pub vt: *const IADLXDisplaySettingsChangedEvent1Vtbl }
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1, *mut *mut IADLXDisplay) -> i32,
    pub IsFreeSyncChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsVSRChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsGPUScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsScalingModeChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsIntegerScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsColorDepthChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsPixelFormatChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsHDCPChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsCustomColorHueChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsCustomColorSaturationChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsCustomColorBrightnessChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsCustomColorTemperatureChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsCustomColorContrastChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsCustomResolutionChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsVariBrightChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
    pub IsDisplayBlankingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent1) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayServices2 { pub vt: *const IADLXDisplayServices2Vtbl }
#[repr(C)]
pub struct IADLXDisplayServices2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayServices2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayServices2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut u16, *mut *mut c_void) -> i32,
    pub GetNumberOfDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut u32) -> i32,
    pub GetDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut *mut IADLXDisplayList) -> i32,
    pub Get3DLUT: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplay3DLUT) -> i32,
    pub GetGamut: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayGamut) -> i32,
    pub GetGamma: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayGamma) -> i32,
    pub GetDisplayChangedHandling: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut *mut IADLXDisplayChangedHandling) -> i32,
    pub GetFreeSync: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayFreeSync) -> i32,
    pub GetVirtualSuperResolution: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayVSR) -> i32,
    pub GetGPUScaling: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayGPUScaling) -> i32,
    pub GetScalingMode: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayScalingMode) -> i32,
    pub GetIntegerScaling: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayIntegerScaling) -> i32,
    pub GetColorDepth: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayColorDepth) -> i32,
    pub GetPixelFormat: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayPixelFormat) -> i32,
    pub GetCustomColor: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomColor) -> i32,
    pub GetHDCP: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayHDCP) -> i32,
    pub GetCustomResolution: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomResolution) -> i32,
    pub GetVariBright: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayVariBright) -> i32,
    pub GetDisplayBlanking: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayBlanking) -> i32,
    pub GetDisplayConnectivityExperience: unsafe extern "system" fn(*mut IADLXDisplayServices2, *mut IADLXDisplay, *mut *mut IADLXDisplayConnectivityExperience) -> i32,
}
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent2 { pub vt: *const IADLXDisplaySettingsChangedEvent2Vtbl }
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2, *mut *mut IADLXDisplay) -> i32,
    pub IsFreeSyncChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsVSRChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsGPUScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsScalingModeChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsIntegerScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsColorDepthChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsPixelFormatChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsHDCPChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsCustomColorHueChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsCustomColorSaturationChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsCustomColorBrightnessChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsCustomColorTemperatureChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsCustomColorContrastChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsCustomResolutionChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsVariBrightChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsDisplayBlankingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
    pub IsDisplayConnectivityExperienceChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent2) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayServices3 { pub vt: *const IADLXDisplayServices3Vtbl }
#[repr(C)]
pub struct IADLXDisplayServices3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayServices3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayServices3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut u16, *mut *mut c_void) -> i32,
    pub GetNumberOfDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut u32) -> i32,
    pub GetDisplays: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut *mut IADLXDisplayList) -> i32,
    pub Get3DLUT: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplay3DLUT) -> i32,
    pub GetGamut: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayGamut) -> i32,
    pub GetGamma: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayGamma) -> i32,
    pub GetDisplayChangedHandling: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut *mut IADLXDisplayChangedHandling) -> i32,
    pub GetFreeSync: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayFreeSync) -> i32,
    pub GetVirtualSuperResolution: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayVSR) -> i32,
    pub GetGPUScaling: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayGPUScaling) -> i32,
    pub GetScalingMode: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayScalingMode) -> i32,
    pub GetIntegerScaling: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayIntegerScaling) -> i32,
    pub GetColorDepth: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayColorDepth) -> i32,
    pub GetPixelFormat: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayPixelFormat) -> i32,
    pub GetCustomColor: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomColor) -> i32,
    pub GetHDCP: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayHDCP) -> i32,
    pub GetCustomResolution: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayCustomResolution) -> i32,
    pub GetVariBright: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayVariBright) -> i32,
    pub GetDisplayBlanking: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayBlanking) -> i32,
    pub GetDisplayConnectivityExperience: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayConnectivityExperience) -> i32,
    pub GetDynamicRefreshRateControl: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayDynamicRefreshRateControl) -> i32,
    pub GetFreeSyncColorAccuracy: unsafe extern "system" fn(*mut IADLXDisplayServices3, *mut IADLXDisplay, *mut *mut IADLXDisplayFreeSyncColorAccuracy) -> i32,
}
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent3 { pub vt: *const IADLXDisplaySettingsChangedEvent3Vtbl }
#[repr(C)]
pub struct IADLXDisplaySettingsChangedEvent3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> ADLX_SYNC_ORIGIN,
    pub GetDisplay: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3, *mut *mut IADLXDisplay) -> i32,
    pub IsFreeSyncChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsVSRChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsGPUScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsScalingModeChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsIntegerScalingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsColorDepthChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsPixelFormatChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsHDCPChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsCustomColorHueChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsCustomColorSaturationChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsCustomColorBrightnessChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsCustomColorTemperatureChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsCustomColorContrastChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsCustomResolutionChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsVariBrightChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsDisplayBlankingChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsDisplayConnectivityExperienceChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsDisplayDynamicRefreshRateControlChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
    pub IsFreeSyncColorAccuracyChanged: unsafe extern "system" fn(*mut IADLXDisplaySettingsChangedEvent3) -> bool,
}
#[repr(C)]
pub struct IADLXDisplayFreeSync { pub vt: *const IADLXDisplayFreeSyncVtbl }
#[repr(C)]
pub struct IADLXDisplayFreeSyncVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayFreeSync) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayFreeSync) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayFreeSync, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayFreeSync, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayFreeSync, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayFreeSync, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayVSR { pub vt: *const IADLXDisplayVSRVtbl }
#[repr(C)]
pub struct IADLXDisplayVSRVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayVSR) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayVSR) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayVSR, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayVSR, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayVSR, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayVSR, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayGPUScaling { pub vt: *const IADLXDisplayGPUScalingVtbl }
#[repr(C)]
pub struct IADLXDisplayGPUScalingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayGPUScaling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayGPUScaling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayGPUScaling, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayGPUScaling, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayGPUScaling, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayGPUScaling, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayScalingMode { pub vt: *const IADLXDisplayScalingModeVtbl }
#[repr(C)]
pub struct IADLXDisplayScalingModeVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayScalingMode) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayScalingMode) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayScalingMode, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayScalingMode, *mut bool) -> i32,
    pub GetMode: unsafe extern "system" fn(*mut IADLXDisplayScalingMode, *mut ADLX_SCALE_MODE) -> i32,
    pub SetMode: unsafe extern "system" fn(*mut IADLXDisplayScalingMode, ADLX_SCALE_MODE) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayIntegerScaling { pub vt: *const IADLXDisplayIntegerScalingVtbl }
#[repr(C)]
pub struct IADLXDisplayIntegerScalingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayIntegerScaling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayIntegerScaling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayIntegerScaling, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayIntegerScaling, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayIntegerScaling, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayIntegerScaling, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayColorDepth { pub vt: *const IADLXDisplayColorDepthVtbl }
#[repr(C)]
pub struct IADLXDisplayColorDepthVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayColorDepth) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayColorDepth) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
    pub GetValue: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut ADLX_COLOR_DEPTH) -> i32,
    pub SetValue: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, ADLX_COLOR_DEPTH) -> i32,
    pub IsSupportedColorDepth: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, ADLX_COLOR_DEPTH, *mut bool) -> i32,
    pub IsSupportedBPC_6: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
    pub IsSupportedBPC_8: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
    pub IsSupportedBPC_10: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
    pub IsSupportedBPC_12: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
    pub IsSupportedBPC_14: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
    pub IsSupportedBPC_16: unsafe extern "system" fn(*mut IADLXDisplayColorDepth, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayPixelFormat { pub vt: *const IADLXDisplayPixelFormatVtbl }
#[repr(C)]
pub struct IADLXDisplayPixelFormatVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut bool) -> i32,
    pub GetValue: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut ADLX_PIXEL_FORMAT) -> i32,
    pub SetValue: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, ADLX_PIXEL_FORMAT) -> i32,
    pub IsSupportedPixelFormat: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, ADLX_PIXEL_FORMAT, *mut bool) -> i32,
    pub IsSupportedRGB444Full: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut bool) -> i32,
    pub IsSupportedYCbCr444: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut bool) -> i32,
    pub IsSupportedYCbCr422: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut bool) -> i32,
    pub IsSupportedRGB444Limited: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut bool) -> i32,
    pub IsSupportedYCbCr420: unsafe extern "system" fn(*mut IADLXDisplayPixelFormat, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayCustomColor { pub vt: *const IADLXDisplayCustomColorVtbl }
#[repr(C)]
pub struct IADLXDisplayCustomColorVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayCustomColor) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayCustomColor) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut u16, *mut *mut c_void) -> i32,
    pub IsHueSupported: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut bool) -> i32,
    pub GetHueRange: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut ADLX_IntRange) -> i32,
    pub GetHue: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut i32) -> i32,
    pub SetHue: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, i32) -> i32,
    pub IsSaturationSupported: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut bool) -> i32,
    pub GetSaturationRange: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut ADLX_IntRange) -> i32,
    pub GetSaturation: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut i32) -> i32,
    pub SetSaturation: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, i32) -> i32,
    pub IsBrightnessSupported: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut bool) -> i32,
    pub GetBrightnessRange: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut ADLX_IntRange) -> i32,
    pub GetBrightness: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut i32) -> i32,
    pub SetBrightness: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, i32) -> i32,
    pub IsContrastSupported: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut bool) -> i32,
    pub GetContrastRange: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut ADLX_IntRange) -> i32,
    pub GetContrast: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut i32) -> i32,
    pub SetContrast: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, i32) -> i32,
    pub IsTemperatureSupported: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut bool) -> i32,
    pub GetTemperatureRange: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut ADLX_IntRange) -> i32,
    pub GetTemperature: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, *mut i32) -> i32,
    pub SetTemperature: unsafe extern "system" fn(*mut IADLXDisplayCustomColor, i32) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayHDCP { pub vt: *const IADLXDisplayHDCPVtbl }
#[repr(C)]
pub struct IADLXDisplayHDCPVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayHDCP) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayHDCP) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayHDCP, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayHDCP, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayHDCP, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayHDCP, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayResolution { pub vt: *const IADLXDisplayResolutionVtbl }
#[repr(C)]
pub struct IADLXDisplayResolutionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayResolution) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayResolution) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayResolution, *mut u16, *mut *mut c_void) -> i32,
    pub GetValue: unsafe extern "system" fn(*mut IADLXDisplayResolution, *mut ADLX_CustomResolution) -> i32,
    pub SetValue: unsafe extern "system" fn(*mut IADLXDisplayResolution, ADLX_CustomResolution) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayResolutionList { pub vt: *const IADLXDisplayResolutionListVtbl }
#[repr(C)]
pub struct IADLXDisplayResolutionListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayResolutionList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXDisplayResolutionList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXDisplayResolutionList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXDisplayResolutionList, *mut IADLXInterface) -> i32,
    pub At_DisplayResolutionList: unsafe extern "system" fn(*mut IADLXDisplayResolutionList, u32, *mut *mut IADLXDisplayResolution) -> i32,
    pub Add_Back_DisplayResolutionList: unsafe extern "system" fn(*mut IADLXDisplayResolutionList, *mut IADLXDisplayResolution) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayCustomResolution { pub vt: *const IADLXDisplayCustomResolutionVtbl }
#[repr(C)]
pub struct IADLXDisplayCustomResolutionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution, *mut bool) -> i32,
    pub GetResolutionList: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution, *mut *mut IADLXDisplayResolutionList) -> i32,
    pub GetCurrentAppliedResolution: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution, *mut *mut IADLXDisplayResolution) -> i32,
    pub CreateNewResolution: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution, *mut IADLXDisplayResolution) -> i32,
    pub DeleteResolution: unsafe extern "system" fn(*mut IADLXDisplayCustomResolution, *mut IADLXDisplayResolution) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayVariBright { pub vt: *const IADLXDisplayVariBrightVtbl }
#[repr(C)]
pub struct IADLXDisplayVariBrightVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright, bool) -> i32,
    pub IsCurrentMaximizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub IsCurrentOptimizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub IsCurrentBalanced: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub IsCurrentOptimizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub IsCurrentMaximizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright, *mut bool) -> i32,
    pub SetMaximizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
    pub SetOptimizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
    pub SetBalanced: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
    pub SetOptimizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
    pub SetMaximizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayVariBright1 { pub vt: *const IADLXDisplayVariBright1Vtbl }
#[repr(C)]
pub struct IADLXDisplayVariBright1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, bool) -> i32,
    pub IsCurrentMaximizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsCurrentOptimizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsCurrentBalanced: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsCurrentOptimizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsCurrentMaximizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub SetMaximizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub SetOptimizeBrightness: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub SetBalanced: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub SetOptimizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub SetMaximizeBattery: unsafe extern "system" fn(*mut IADLXDisplayVariBright1) -> i32,
    pub IsBacklightAdaptiveSupported: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsBacklightAdaptiveEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub SetBacklightAdaptiveEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, bool) -> i32,
    pub IsBatteryLifeSupported: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsBatteryLifeEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub SetBatteryLifeEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, bool) -> i32,
    pub IsWindowsPowerModeSupported: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsWindowsPowerModeEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub SetWindowsPowerModeEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, bool) -> i32,
    pub IsFullScreenVideoSupported: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub IsFullScreenVideoEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, *mut bool) -> i32,
    pub SetFullScreenVideoEnabled: unsafe extern "system" fn(*mut IADLXDisplayVariBright1, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayConnectivityExperience { pub vt: *const IADLXDisplayConnectivityExperienceVtbl }
#[repr(C)]
pub struct IADLXDisplayConnectivityExperienceVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedHDMIQualityDetection: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut bool) -> i32,
    pub IsSupportedDPLink: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut bool) -> i32,
    pub IsEnabledHDMIQualityDetection: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut bool) -> i32,
    pub SetEnabledHDMIQualityDetection: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, bool) -> i32,
    pub GetDPLinkRate: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut ADLX_DP_LINK_RATE) -> i32,
    pub GetNumberOfActiveLanes: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut u32) -> i32,
    pub GetNumberOfTotalLanes: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut u32) -> i32,
    pub GetRelativePreEmphasis: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut i32) -> i32,
    pub SetRelativePreEmphasis: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, i32) -> i32,
    pub GetRelativeVoltageSwing: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut i32) -> i32,
    pub SetRelativeVoltageSwing: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, i32) -> i32,
    pub IsEnabledLinkProtection: unsafe extern "system" fn(*mut IADLXDisplayConnectivityExperience, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayBlanking { pub vt: *const IADLXDisplayBlankingVtbl }
#[repr(C)]
pub struct IADLXDisplayBlankingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayBlanking) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayBlanking) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayBlanking, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayBlanking, *mut bool) -> i32,
    pub IsCurrentBlanked: unsafe extern "system" fn(*mut IADLXDisplayBlanking, *mut bool) -> i32,
    pub IsCurrentUnblanked: unsafe extern "system" fn(*mut IADLXDisplayBlanking, *mut bool) -> i32,
    pub SetBlanked: unsafe extern "system" fn(*mut IADLXDisplayBlanking) -> i32,
    pub SetUnblanked: unsafe extern "system" fn(*mut IADLXDisplayBlanking) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayDynamicRefreshRateControl { pub vt: *const IADLXDisplayDynamicRefreshRateControlVtbl }
#[repr(C)]
pub struct IADLXDisplayDynamicRefreshRateControlVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayDynamicRefreshRateControl) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayDynamicRefreshRateControl) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayDynamicRefreshRateControl, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayDynamicRefreshRateControl, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayDynamicRefreshRateControl, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayDynamicRefreshRateControl, bool) -> i32,
}
#[repr(C)]
pub struct IADLXDisplayFreeSyncColorAccuracy { pub vt: *const IADLXDisplayFreeSyncColorAccuracyVtbl }
#[repr(C)]
pub struct IADLXDisplayFreeSyncColorAccuracyVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXDisplayFreeSyncColorAccuracy) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXDisplayFreeSyncColorAccuracy) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXDisplayFreeSyncColorAccuracy, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXDisplayFreeSyncColorAccuracy, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXDisplayFreeSyncColorAccuracy, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXDisplayFreeSyncColorAccuracy, bool) -> i32,
}
#[repr(C)]
pub struct IADLXGPUAutoTuningCompleteEvent { pub vt: *const IADLXGPUAutoTuningCompleteEventVtbl }
#[repr(C)]
pub struct IADLXGPUAutoTuningCompleteEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteEvent, *mut u16, *mut *mut c_void) -> i32,
    pub IsUndervoltGPUCompleted: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteEvent) -> bool,
    pub IsOverclockGPUCompleted: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteEvent) -> bool,
    pub IsOverclockVRAMCompleted: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteEvent) -> bool,
}
#[repr(C)]
pub struct IADLXGPUAutoTuningCompleteListener { pub vt: *const IADLXGPUAutoTuningCompleteListenerVtbl }
#[repr(C)]
pub struct IADLXGPUAutoTuningCompleteListenerVtbl {
    pub OnGPUAutoTuningComplete: unsafe extern "system" fn(*mut IADLXGPUAutoTuningCompleteListener, *mut IADLXGPUAutoTuningCompleteEvent) -> bool,
}
#[repr(C)]
pub struct IADLXGPUAutoTuning { pub vt: *const IADLXGPUAutoTuningVtbl }
#[repr(C)]
pub struct IADLXGPUAutoTuningVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUAutoTuning) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUAutoTuning) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedUndervoltGPU: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut bool) -> i32,
    pub IsSupportedOverclockGPU: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut bool) -> i32,
    pub IsSupportedOverclockVRAM: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut bool) -> i32,
    pub IsCurrentUndervoltGPU: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut bool) -> i32,
    pub IsCurrentOverclockGPU: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut bool) -> i32,
    pub IsCurrentOverclockVRAM: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut bool) -> i32,
    pub StartUndervoltGPU: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut IADLXGPUAutoTuningCompleteListener) -> i32,
    pub StartOverclockGPU: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut IADLXGPUAutoTuningCompleteListener) -> i32,
    pub StartOverclockVRAM: unsafe extern "system" fn(*mut IADLXGPUAutoTuning, *mut IADLXGPUAutoTuningCompleteListener) -> i32,
}
#[repr(C)]
pub struct IADLXManualFanTuningState { pub vt: *const IADLXManualFanTuningStateVtbl }
#[repr(C)]
pub struct IADLXManualFanTuningStateVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualFanTuningState) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualFanTuningState) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualFanTuningState, *mut u16, *mut *mut c_void) -> i32,
    pub GetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuningState, *mut i32) -> i32,
    pub SetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuningState, i32) -> i32,
    pub GetTemperature: unsafe extern "system" fn(*mut IADLXManualFanTuningState, *mut i32) -> i32,
    pub SetTemperature: unsafe extern "system" fn(*mut IADLXManualFanTuningState, i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualFanTuningStateList { pub vt: *const IADLXManualFanTuningStateListVtbl }
#[repr(C)]
pub struct IADLXManualFanTuningStateListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList, *mut IADLXInterface) -> i32,
    pub At_ManualFanTuningStateList: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList, u32, *mut *mut IADLXManualFanTuningState) -> i32,
    pub Add_Back_ManualFanTuningStateList: unsafe extern "system" fn(*mut IADLXManualFanTuningStateList, *mut IADLXManualFanTuningState) -> i32,
}
#[repr(C)]
pub struct IADLXManualFanTuning { pub vt: *const IADLXManualFanTuningVtbl }
#[repr(C)]
pub struct IADLXManualFanTuningVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualFanTuning) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualFanTuning) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut u16, *mut *mut c_void) -> i32,
    pub GetFanTuningRanges: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut ADLX_IntRange, *mut ADLX_IntRange) -> i32,
    pub GetFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut *mut IADLXManualFanTuningStateList) -> i32,
    pub GetEmptyFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut *mut IADLXManualFanTuningStateList) -> i32,
    pub IsValidFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut IADLXManualFanTuningStateList, *mut i32) -> i32,
    pub SetFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut IADLXManualFanTuningStateList) -> i32,
    pub IsSupportedZeroRPM: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut bool) -> i32,
    pub GetZeroRPMState: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut bool) -> i32,
    pub SetZeroRPMState: unsafe extern "system" fn(*mut IADLXManualFanTuning, bool) -> i32,
    pub IsSupportedMinAcousticLimit: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut bool) -> i32,
    pub GetMinAcousticLimitRange: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut ADLX_IntRange) -> i32,
    pub GetMinAcousticLimit: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut i32) -> i32,
    pub SetMinAcousticLimit: unsafe extern "system" fn(*mut IADLXManualFanTuning, i32) -> i32,
    pub IsSupportedMinFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut bool) -> i32,
    pub GetMinFanSpeedRange: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut ADLX_IntRange) -> i32,
    pub GetMinFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut i32) -> i32,
    pub SetMinFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning, i32) -> i32,
    pub IsSupportedTargetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut bool) -> i32,
    pub GetTargetFanSpeedRange: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut ADLX_IntRange) -> i32,
    pub GetTargetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning, *mut i32) -> i32,
    pub SetTargetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning, i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualFanTuning1 { pub vt: *const IADLXManualFanTuning1Vtbl }
#[repr(C)]
pub struct IADLXManualFanTuning1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualFanTuning1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualFanTuning1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut u16, *mut *mut c_void) -> i32,
    pub GetFanTuningRanges: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut ADLX_IntRange, *mut ADLX_IntRange) -> i32,
    pub GetFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut *mut IADLXManualFanTuningStateList) -> i32,
    pub GetEmptyFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut *mut IADLXManualFanTuningStateList) -> i32,
    pub IsValidFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut IADLXManualFanTuningStateList, *mut i32) -> i32,
    pub SetFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut IADLXManualFanTuningStateList) -> i32,
    pub IsSupportedZeroRPM: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut bool) -> i32,
    pub GetZeroRPMState: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut bool) -> i32,
    pub SetZeroRPMState: unsafe extern "system" fn(*mut IADLXManualFanTuning1, bool) -> i32,
    pub IsSupportedMinAcousticLimit: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut bool) -> i32,
    pub GetMinAcousticLimitRange: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut ADLX_IntRange) -> i32,
    pub GetMinAcousticLimit: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut i32) -> i32,
    pub SetMinAcousticLimit: unsafe extern "system" fn(*mut IADLXManualFanTuning1, i32) -> i32,
    pub IsSupportedMinFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut bool) -> i32,
    pub GetMinFanSpeedRange: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut ADLX_IntRange) -> i32,
    pub GetMinFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut i32) -> i32,
    pub SetMinFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning1, i32) -> i32,
    pub IsSupportedTargetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut bool) -> i32,
    pub GetTargetFanSpeedRange: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut ADLX_IntRange) -> i32,
    pub GetTargetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut i32) -> i32,
    pub SetTargetFanSpeed: unsafe extern "system" fn(*mut IADLXManualFanTuning1, i32) -> i32,
    pub GetDefaultFanTuningStates: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut *mut IADLXManualFanTuningStateList) -> i32,
    pub GetMinAcousticLimitDefault: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut i32) -> i32,
    pub GetMinFanSpeedDefault: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut i32) -> i32,
    pub GetTargetFanSpeedDefault: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut i32) -> i32,
    pub GetDefaultZeroRPMState: unsafe extern "system" fn(*mut IADLXManualFanTuning1, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXManualGraphicsTuning1 { pub vt: *const IADLXManualGraphicsTuning1Vtbl }
#[repr(C)]
pub struct IADLXManualGraphicsTuning1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1, *mut u16, *mut *mut c_void) -> i32,
    pub GetGPUTuningRanges: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1, *mut ADLX_IntRange, *mut ADLX_IntRange) -> i32,
    pub GetGPUTuningStates: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1, *mut *mut IADLXManualTuningStateList) -> i32,
    pub GetEmptyGPUTuningStates: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1, *mut *mut IADLXManualTuningStateList) -> i32,
    pub IsValidGPUTuningStates: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1, *mut IADLXManualTuningStateList, *mut i32) -> i32,
    pub SetGPUTuningStates: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning1, *mut IADLXManualTuningStateList) -> i32,
}
#[repr(C)]
pub struct IADLXManualGraphicsTuning2 { pub vt: *const IADLXManualGraphicsTuning2Vtbl }
#[repr(C)]
pub struct IADLXManualGraphicsTuning2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut u16, *mut *mut c_void) -> i32,
    pub GetGPUMinFrequencyRange: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut ADLX_IntRange) -> i32,
    pub GetGPUMinFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut i32) -> i32,
    pub SetGPUMinFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, i32) -> i32,
    pub GetGPUMaxFrequencyRange: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut ADLX_IntRange) -> i32,
    pub GetGPUMaxFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut i32) -> i32,
    pub SetGPUMaxFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, i32) -> i32,
    pub GetGPUVoltageRange: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut ADLX_IntRange) -> i32,
    pub GetGPUVoltage: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, *mut i32) -> i32,
    pub SetGPUVoltage: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2, i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualGraphicsTuning2_1 { pub vt: *const IADLXManualGraphicsTuning2_1Vtbl }
#[repr(C)]
pub struct IADLXManualGraphicsTuning2_1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut u16, *mut *mut c_void) -> i32,
    pub GetGPUMinFrequencyRange: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut ADLX_IntRange) -> i32,
    pub GetGPUMinFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut i32) -> i32,
    pub SetGPUMinFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, i32) -> i32,
    pub GetGPUMaxFrequencyRange: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut ADLX_IntRange) -> i32,
    pub GetGPUMaxFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut i32) -> i32,
    pub SetGPUMaxFrequency: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, i32) -> i32,
    pub GetGPUVoltageRange: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut ADLX_IntRange) -> i32,
    pub GetGPUVoltage: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut i32) -> i32,
    pub SetGPUVoltage: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, i32) -> i32,
    pub GetGPUMinFrequencyDefault: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut i32) -> i32,
    pub GetGPUMaxFrequencyDefault: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut i32) -> i32,
    pub GetGPUVoltageDefault: unsafe extern "system" fn(*mut IADLXManualGraphicsTuning2_1, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualPowerTuning { pub vt: *const IADLXManualPowerTuningVtbl }
#[repr(C)]
pub struct IADLXManualPowerTuningVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualPowerTuning) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualPowerTuning) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualPowerTuning, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerLimitRange: unsafe extern "system" fn(*mut IADLXManualPowerTuning, *mut ADLX_IntRange) -> i32,
    pub GetPowerLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning, *mut i32) -> i32,
    pub SetPowerLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning, i32) -> i32,
    pub IsSupportedTDCLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning, *mut bool) -> i32,
    pub GetTDCLimitRange: unsafe extern "system" fn(*mut IADLXManualPowerTuning, *mut ADLX_IntRange) -> i32,
    pub GetTDCLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning, *mut i32) -> i32,
    pub SetTDCLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning, i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualPowerTuning1 { pub vt: *const IADLXManualPowerTuning1Vtbl }
#[repr(C)]
pub struct IADLXManualPowerTuning1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualPowerTuning1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualPowerTuning1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerLimitRange: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut ADLX_IntRange) -> i32,
    pub GetPowerLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut i32) -> i32,
    pub SetPowerLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, i32) -> i32,
    pub IsSupportedTDCLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut bool) -> i32,
    pub GetTDCLimitRange: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut ADLX_IntRange) -> i32,
    pub GetTDCLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut i32) -> i32,
    pub SetTDCLimit: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, i32) -> i32,
    pub GetPowerLimitDefault: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut i32) -> i32,
    pub GetTDCLimitDefault: unsafe extern "system" fn(*mut IADLXManualPowerTuning1, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualVRAMTuning1 { pub vt: *const IADLXManualVRAMTuning1Vtbl }
#[repr(C)]
pub struct IADLXManualVRAMTuning1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedMemoryTiming: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut bool) -> i32,
    pub GetSupportedMemoryTimingDescriptionList: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut *mut IADLXMemoryTimingDescriptionList) -> i32,
    pub GetMemoryTimingDescription: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
    pub SetMemoryTimingDescription: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
    pub GetVRAMTuningRanges: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut ADLX_IntRange, *mut ADLX_IntRange) -> i32,
    pub GetVRAMTuningStates: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut *mut IADLXManualTuningStateList) -> i32,
    pub GetEmptyVRAMTuningStates: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut *mut IADLXManualTuningStateList) -> i32,
    pub IsValidVRAMTuningStates: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut IADLXManualTuningStateList, *mut i32) -> i32,
    pub SetVRAMTuningStates: unsafe extern "system" fn(*mut IADLXManualVRAMTuning1, *mut IADLXManualTuningStateList) -> i32,
}
#[repr(C)]
pub struct IADLXManualVRAMTuning2 { pub vt: *const IADLXManualVRAMTuning2Vtbl }
#[repr(C)]
pub struct IADLXManualVRAMTuning2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedMemoryTiming: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, *mut bool) -> i32,
    pub GetSupportedMemoryTimingDescriptionList: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, *mut *mut IADLXMemoryTimingDescriptionList) -> i32,
    pub GetMemoryTimingDescription: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, *mut ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
    pub SetMemoryTimingDescription: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
    pub GetMaxVRAMFrequencyRange: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, *mut ADLX_IntRange) -> i32,
    pub GetMaxVRAMFrequency: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, *mut i32) -> i32,
    pub SetMaxVRAMFrequency: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2, i32) -> i32,
}
#[repr(C)]
pub struct IADLXManualVRAMTuning2_1 { pub vt: *const IADLXManualVRAMTuning2_1Vtbl }
#[repr(C)]
pub struct IADLXManualVRAMTuning2_1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedMemoryTiming: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut bool) -> i32,
    pub GetSupportedMemoryTimingDescriptionList: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut *mut IADLXMemoryTimingDescriptionList) -> i32,
    pub GetMemoryTimingDescription: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
    pub SetMemoryTimingDescription: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
    pub GetMaxVRAMFrequencyRange: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut ADLX_IntRange) -> i32,
    pub GetMaxVRAMFrequency: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut i32) -> i32,
    pub SetMaxVRAMFrequency: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, i32) -> i32,
    pub GetMaxVRAMFrequencyDefault: unsafe extern "system" fn(*mut IADLXManualVRAMTuning2_1, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUPresetTuning { pub vt: *const IADLXGPUPresetTuningVtbl }
#[repr(C)]
pub struct IADLXGPUPresetTuningVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedPowerSaver: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsSupportedQuiet: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsSupportedBalanced: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsSupportedTurbo: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsSupportedRage: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsCurrentPowerSaver: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsCurrentQuiet: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsCurrentBalanced: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsCurrentTurbo: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub IsCurrentRage: unsafe extern "system" fn(*mut IADLXGPUPresetTuning, *mut bool) -> i32,
    pub SetPowerSaver: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
    pub SetQuiet: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
    pub SetBalanced: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
    pub SetTurbo: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
    pub SetRage: unsafe extern "system" fn(*mut IADLXGPUPresetTuning) -> i32,
}
#[repr(C)]
pub struct IADLXManualTuningState { pub vt: *const IADLXManualTuningStateVtbl }
#[repr(C)]
pub struct IADLXManualTuningStateVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualTuningState) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualTuningState) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualTuningState, *mut u16, *mut *mut c_void) -> i32,
    pub GetFrequency: unsafe extern "system" fn(*mut IADLXManualTuningState, *mut i32) -> i32,
    pub SetFrequency: unsafe extern "system" fn(*mut IADLXManualTuningState, i32) -> i32,
    pub GetVoltage: unsafe extern "system" fn(*mut IADLXManualTuningState, *mut i32) -> i32,
    pub SetVoltage: unsafe extern "system" fn(*mut IADLXManualTuningState, i32) -> i32,
}
#[repr(C)]
pub struct IADLXMemoryTimingDescription { pub vt: *const IADLXMemoryTimingDescriptionVtbl }
#[repr(C)]
pub struct IADLXMemoryTimingDescriptionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXMemoryTimingDescription) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXMemoryTimingDescription) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXMemoryTimingDescription, *mut u16, *mut *mut c_void) -> i32,
    pub GetDescription: unsafe extern "system" fn(*mut IADLXMemoryTimingDescription, *mut ADLX_MEMORYTIMING_DESCRIPTION) -> i32,
}
#[repr(C)]
pub struct IADLXManualTuningStateList { pub vt: *const IADLXManualTuningStateListVtbl }
#[repr(C)]
pub struct IADLXManualTuningStateListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXManualTuningStateList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXManualTuningStateList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXManualTuningStateList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXManualTuningStateList, *mut IADLXInterface) -> i32,
    pub At_ManualTuningStateList: unsafe extern "system" fn(*mut IADLXManualTuningStateList, u32, *mut *mut IADLXManualTuningState) -> i32,
    pub Add_Back_ManualTuningStateList: unsafe extern "system" fn(*mut IADLXManualTuningStateList, *mut IADLXManualTuningState) -> i32,
}
#[repr(C)]
pub struct IADLXMemoryTimingDescriptionList { pub vt: *const IADLXMemoryTimingDescriptionListVtbl }
#[repr(C)]
pub struct IADLXMemoryTimingDescriptionListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList, *mut IADLXInterface) -> i32,
    pub At_MemoryTimingDescriptionList: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList, u32, *mut *mut IADLXMemoryTimingDescription) -> i32,
    pub Add_Back_MemoryTimingDescriptionList: unsafe extern "system" fn(*mut IADLXMemoryTimingDescriptionList, *mut IADLXMemoryTimingDescription) -> i32,
}
#[repr(C)]
pub struct IADLXGPUTuningChangedEvent { pub vt: *const IADLXGPUTuningChangedEventVtbl }
#[repr(C)]
pub struct IADLXGPUTuningChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent, *mut *mut IADLXGPU) -> i32,
    pub IsAutomaticTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> bool,
    pub IsPresetTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> bool,
    pub IsManualGPUCLKTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> bool,
    pub IsManualVRAMTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> bool,
    pub IsManualFanTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> bool,
    pub IsManualPowerTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXGPUTuningChangedListener { pub vt: *const IADLXGPUTuningChangedListenerVtbl }
#[repr(C)]
pub struct IADLXGPUTuningChangedListenerVtbl {
    pub OnGPUTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedListener, *mut IADLXGPUTuningChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXGPUTuningChangedHandling { pub vt: *const IADLXGPUTuningChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXGPUTuningChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUTuningChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUTuningChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUTuningChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddGPUTuningEventListener: unsafe extern "system" fn(*mut IADLXGPUTuningChangedHandling, *mut IADLXGPUTuningChangedListener) -> i32,
    pub RemoveGPUTuningEventListener: unsafe extern "system" fn(*mut IADLXGPUTuningChangedHandling, *mut IADLXGPUTuningChangedListener) -> i32,
}
#[repr(C)]
pub struct IADLXGPUTuningServices { pub vt: *const IADLXGPUTuningServicesVtbl }
#[repr(C)]
pub struct IADLXGPUTuningServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUTuningServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUTuningServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetGPUTuningChangedHandling: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut *mut IADLXGPUTuningChangedHandling) -> i32,
    pub IsAtFactory: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub ResetToFactory: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU) -> i32,
    pub IsSupportedAutoTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedPresetTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualGFXTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualVRAMTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualFanTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualPowerTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut bool) -> i32,
    pub GetAutoTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetPresetTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualGFXTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualVRAMTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualFanTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualPowerTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
}
#[repr(C)]
pub struct IADLXGPUTuningServices1 { pub vt: *const IADLXGPUTuningServices1Vtbl }
#[repr(C)]
pub struct IADLXGPUTuningServices1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUTuningServices1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUTuningServices1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut u16, *mut *mut c_void) -> i32,
    pub GetGPUTuningChangedHandling: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut *mut IADLXGPUTuningChangedHandling) -> i32,
    pub IsAtFactory: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub ResetToFactory: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU) -> i32,
    pub IsSupportedAutoTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedPresetTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualGFXTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualVRAMTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualFanTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub IsSupportedManualPowerTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut bool) -> i32,
    pub GetAutoTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetPresetTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualGFXTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualVRAMTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualFanTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetManualPowerTuning: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXInterface) -> i32,
    pub GetSmartAccessMemory: unsafe extern "system" fn(*mut IADLXGPUTuningServices1, *mut IADLXGPU, *mut *mut IADLXSmartAccessMemory) -> i32,
}
#[repr(C)]
pub struct IADLXGPUTuningChangedEvent1 { pub vt: *const IADLXGPUTuningChangedEvent1Vtbl }
#[repr(C)]
pub struct IADLXGPUTuningChangedEvent1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1, *mut *mut IADLXGPU) -> i32,
    pub IsAutomaticTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub IsPresetTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub IsManualGPUCLKTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub IsManualVRAMTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub IsManualFanTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub IsManualPowerTuningChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub IsSmartAccessMemoryChanged: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1) -> bool,
    pub GetSmartAccessMemoryStatus: unsafe extern "system" fn(*mut IADLXGPUTuningChangedEvent1, *mut bool, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXI2C { pub vt: *const IADLXI2CVtbl }
#[repr(C)]
pub struct IADLXI2CVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXI2C) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXI2C) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXI2C, *mut u16, *mut *mut c_void) -> i32,
    pub Version: unsafe extern "system" fn(*mut IADLXI2C, *mut i32, *mut i32) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXI2C, ADLX_I2C_LINE, i32, *mut bool) -> i32,
    pub Read: unsafe extern "system" fn(*mut IADLXI2C, ADLX_I2C_LINE, i32, i32, i32, i32, *mut u8) -> i32,
    pub RepeatedStartRead: unsafe extern "system" fn(*mut IADLXI2C, ADLX_I2C_LINE, i32, i32, i32, i32, *mut u8) -> i32,
    pub Write: unsafe extern "system" fn(*mut IADLXI2C, ADLX_I2C_LINE, i32, i32, i32, i32, *mut u8) -> i32,
}
#[repr(C)]
pub struct IADLXLog { pub vt: *const IADLXLogVtbl }
#[repr(C)]
pub struct IADLXLogVtbl {
    pub WriteLog: unsafe extern "system" fn(*mut IADLXLog, *mut u16) -> i32,
}
#[repr(C)]
pub struct IADLXVideoUpscale { pub vt: *const IADLXVideoUpscaleVtbl }
#[repr(C)]
pub struct IADLXVideoUpscaleVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXVideoUpscale) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXVideoUpscale) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXVideoUpscale, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXVideoUpscale, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXVideoUpscale, *mut bool) -> i32,
    pub GetSharpnessRange: unsafe extern "system" fn(*mut IADLXVideoUpscale, *mut ADLX_IntRange) -> i32,
    pub GetSharpness: unsafe extern "system" fn(*mut IADLXVideoUpscale, *mut i32) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXVideoUpscale, bool) -> i32,
    pub SetSharpness: unsafe extern "system" fn(*mut IADLXVideoUpscale, i32) -> i32,
}
#[repr(C)]
pub struct IADLXVideoSuperResolution { pub vt: *const IADLXVideoSuperResolutionVtbl }
#[repr(C)]
pub struct IADLXVideoSuperResolutionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXVideoSuperResolution) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXVideoSuperResolution) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXVideoSuperResolution, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXVideoSuperResolution, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXVideoSuperResolution, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXVideoSuperResolution, bool) -> i32,
}
#[repr(C)]
pub struct IADLXMultimediaChangedEvent { pub vt: *const IADLXMultimediaChangedEventVtbl }
#[repr(C)]
pub struct IADLXMultimediaChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent, *mut *mut IADLXGPU) -> i32,
    pub IsVideoUpscaleChanged: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent) -> bool,
    pub IsVideoSuperResolutionChanged: unsafe extern "system" fn(*mut IADLXMultimediaChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXMultimediaChangedEventListener { pub vt: *const IADLXMultimediaChangedEventListenerVtbl }
#[repr(C)]
pub struct IADLXMultimediaChangedEventListenerVtbl {
    pub OnMultimediaChanged: unsafe extern "system" fn(*mut IADLXMultimediaChangedEventListener, *mut IADLXMultimediaChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXMultimediaChangedHandling { pub vt: *const IADLXMultimediaChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXMultimediaChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXMultimediaChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXMultimediaChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXMultimediaChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddMultimediaEventListener: unsafe extern "system" fn(*mut IADLXMultimediaChangedHandling, *mut IADLXMultimediaChangedEventListener) -> i32,
    pub RemoveMultimediaEventListener: unsafe extern "system" fn(*mut IADLXMultimediaChangedHandling, *mut IADLXMultimediaChangedEventListener) -> i32,
}
#[repr(C)]
pub struct IADLXMultimediaServices { pub vt: *const IADLXMultimediaServicesVtbl }
#[repr(C)]
pub struct IADLXMultimediaServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXMultimediaServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXMultimediaServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXMultimediaServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetMultimediaChangedHandling: unsafe extern "system" fn(*mut IADLXMultimediaServices, *mut *mut IADLXMultimediaChangedHandling) -> i32,
    pub GetVideoUpscale: unsafe extern "system" fn(*mut IADLXMultimediaServices, *mut IADLXGPU, *mut *mut IADLXVideoUpscale) -> i32,
    pub GetVideoSuperResolution: unsafe extern "system" fn(*mut IADLXMultimediaServices, *mut IADLXGPU, *mut *mut IADLXVideoSuperResolution) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetricsSupport { pub vt: *const IADLXGPUMetricsSupportVtbl }
#[repr(C)]
pub struct IADLXGPUMetricsSupportVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedGPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub IsSupportedGPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
    pub GetGPUUsageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUHotspotTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUFanSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUVoltageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUTotalBoardPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetGPUIntakeTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXSystemMetricsSupport { pub vt: *const IADLXSystemMetricsSupportVtbl }
#[repr(C)]
pub struct IADLXSystemMetricsSupportVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedCPUUsage: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut bool) -> i32,
    pub IsSupportedSystemRAM: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut bool) -> i32,
    pub IsSupportedSmartShift: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut bool) -> i32,
    pub GetCPUUsageRange: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetSystemRAMRange: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut i32, *mut i32) -> i32,
    pub GetSmartShiftRange: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport, *mut i32, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetrics { pub vt: *const IADLXGPUMetricsVtbl }
#[repr(C)]
pub struct IADLXGPUMetricsVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetrics) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetrics) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut i64) -> i32,
    pub GPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut f64) -> i32,
    pub GPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut i32) -> i32,
    pub GPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut i32) -> i32,
    pub GPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut f64) -> i32,
    pub GPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut f64) -> i32,
    pub GPUPower: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut f64) -> i32,
    pub GPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut f64) -> i32,
    pub GPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut i32) -> i32,
    pub GPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut i32) -> i32,
    pub GPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut i32) -> i32,
    pub GPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics, *mut f64) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetricsList { pub vt: *const IADLXGPUMetricsListVtbl }
#[repr(C)]
pub struct IADLXGPUMetricsListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetricsList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXGPUMetricsList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXGPUMetricsList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXGPUMetricsList, *mut IADLXInterface) -> i32,
    pub At_GPUMetricsList: unsafe extern "system" fn(*mut IADLXGPUMetricsList, u32, *mut *mut IADLXGPUMetrics) -> i32,
    pub Add_Back_GPUMetricsList: unsafe extern "system" fn(*mut IADLXGPUMetricsList, *mut IADLXGPUMetrics) -> i32,
}
#[repr(C)]
pub struct IADLXSystemMetrics { pub vt: *const IADLXSystemMetricsVtbl }
#[repr(C)]
pub struct IADLXSystemMetricsVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystemMetrics) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystemMetrics) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystemMetrics, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXSystemMetrics, *mut i64) -> i32,
    pub CPUUsage: unsafe extern "system" fn(*mut IADLXSystemMetrics, *mut f64) -> i32,
    pub SystemRAM: unsafe extern "system" fn(*mut IADLXSystemMetrics, *mut i32) -> i32,
    pub SmartShift: unsafe extern "system" fn(*mut IADLXSystemMetrics, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXSystemMetricsList { pub vt: *const IADLXSystemMetricsListVtbl }
#[repr(C)]
pub struct IADLXSystemMetricsListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystemMetricsList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXSystemMetricsList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXSystemMetricsList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXSystemMetricsList, *mut IADLXInterface) -> i32,
    pub At_SystemMetricsList: unsafe extern "system" fn(*mut IADLXSystemMetricsList, u32, *mut *mut IADLXSystemMetrics) -> i32,
    pub Add_Back_SystemMetricsList: unsafe extern "system" fn(*mut IADLXSystemMetricsList, *mut IADLXSystemMetrics) -> i32,
}
#[repr(C)]
pub struct IADLXFPS { pub vt: *const IADLXFPSVtbl }
#[repr(C)]
pub struct IADLXFPSVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXFPS) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXFPS) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXFPS, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXFPS, *mut i64) -> i32,
    pub FPS: unsafe extern "system" fn(*mut IADLXFPS, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXFPSList { pub vt: *const IADLXFPSListVtbl }
#[repr(C)]
pub struct IADLXFPSListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXFPSList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXFPSList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXFPSList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXFPSList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXFPSList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXFPSList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXFPSList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXFPSList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXFPSList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXFPSList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXFPSList, *mut IADLXInterface) -> i32,
    pub At_FPSList: unsafe extern "system" fn(*mut IADLXFPSList, u32, *mut *mut IADLXFPS) -> i32,
    pub Add_Back_FPSList: unsafe extern "system" fn(*mut IADLXFPSList, *mut IADLXFPS) -> i32,
}
#[repr(C)]
pub struct IADLXAllMetrics { pub vt: *const IADLXAllMetricsVtbl }
#[repr(C)]
pub struct IADLXAllMetricsVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXAllMetrics) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXAllMetrics) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXAllMetrics, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXAllMetrics, *mut i64) -> i32,
    pub GetSystemMetrics: unsafe extern "system" fn(*mut IADLXAllMetrics, *mut *mut IADLXSystemMetrics) -> i32,
    pub GetFPS: unsafe extern "system" fn(*mut IADLXAllMetrics, *mut *mut IADLXFPS) -> i32,
    pub GetGPUMetrics: unsafe extern "system" fn(*mut IADLXAllMetrics, *mut IADLXGPU, *mut *mut IADLXGPUMetrics) -> i32,
}
#[repr(C)]
pub struct IADLXAllMetricsList { pub vt: *const IADLXAllMetricsListVtbl }
#[repr(C)]
pub struct IADLXAllMetricsListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXAllMetricsList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXAllMetricsList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXAllMetricsList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXAllMetricsList, *mut IADLXInterface) -> i32,
    pub At_AllMetricsList: unsafe extern "system" fn(*mut IADLXAllMetricsList, u32, *mut *mut IADLXAllMetrics) -> i32,
    pub Add_Back_AllMetricsList: unsafe extern "system" fn(*mut IADLXAllMetricsList, *mut IADLXAllMetrics) -> i32,
}
#[repr(C)]
pub struct IADLXPerformanceMonitoringServices { pub vt: *const IADLXPerformanceMonitoringServicesVtbl }
#[repr(C)]
pub struct IADLXPerformanceMonitoringServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetSamplingIntervalRange: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut ADLX_IntRange) -> i32,
    pub SetSamplingInterval: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, i32) -> i32,
    pub GetSamplingInterval: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut i32) -> i32,
    pub GetMaxPerformanceMetricsHistorySizeRange: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut ADLX_IntRange) -> i32,
    pub SetMaxPerformanceMetricsHistorySize: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, i32) -> i32,
    pub GetMaxPerformanceMetricsHistorySize: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut i32) -> i32,
    pub ClearPerformanceMetricsHistory: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices) -> i32,
    pub GetCurrentPerformanceMetricsHistorySize: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut i32) -> i32,
    pub StartPerformanceMetricsTracking: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices) -> i32,
    pub StopPerformanceMetricsTracking: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices) -> i32,
    pub GetAllMetricsHistory: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, i32, i32, *mut *mut IADLXAllMetricsList) -> i32,
    pub GetGPUMetricsHistory: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut IADLXGPU, i32, i32, *mut *mut IADLXGPUMetricsList) -> i32,
    pub GetSystemMetricsHistory: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, i32, i32, *mut *mut IADLXSystemMetricsList) -> i32,
    pub GetFPSHistory: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, i32, i32, *mut *mut IADLXFPSList) -> i32,
    pub GetCurrentAllMetrics: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut *mut IADLXAllMetrics) -> i32,
    pub GetCurrentGPUMetrics: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut IADLXGPU, *mut *mut IADLXGPUMetrics) -> i32,
    pub GetCurrentSystemMetrics: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut *mut IADLXSystemMetrics) -> i32,
    pub GetCurrentFPS: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut *mut IADLXFPS) -> i32,
    pub GetSupportedGPUMetrics: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut IADLXGPU, *mut *mut IADLXGPUMetricsSupport) -> i32,
    pub GetSupportedSystemMetrics: unsafe extern "system" fn(*mut IADLXPerformanceMonitoringServices, *mut *mut IADLXSystemMetricsSupport) -> i32,
}
#[repr(C)]
pub struct IADLXSystemMetricsSupport1 { pub vt: *const IADLXSystemMetricsSupport1Vtbl }
#[repr(C)]
pub struct IADLXSystemMetricsSupport1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedCPUUsage: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedSystemRAM: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedSmartShift: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut bool) -> i32,
    pub GetCPUUsageRange: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetSystemRAMRange: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetSmartShiftRange: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub IsSupportedPowerDistribution: unsafe extern "system" fn(*mut IADLXSystemMetricsSupport1, *mut bool) -> i32,
}
#[repr(C)]
pub struct IADLXSystemMetrics1 { pub vt: *const IADLXSystemMetrics1Vtbl }
#[repr(C)]
pub struct IADLXSystemMetrics1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystemMetrics1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystemMetrics1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystemMetrics1, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXSystemMetrics1, *mut i64) -> i32,
    pub CPUUsage: unsafe extern "system" fn(*mut IADLXSystemMetrics1, *mut f64) -> i32,
    pub SystemRAM: unsafe extern "system" fn(*mut IADLXSystemMetrics1, *mut i32) -> i32,
    pub SmartShift: unsafe extern "system" fn(*mut IADLXSystemMetrics1, *mut i32) -> i32,
    pub PowerDistribution: unsafe extern "system" fn(*mut IADLXSystemMetrics1, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetricsSupport1 { pub vt: *const IADLXGPUMetricsSupport1Vtbl }
#[repr(C)]
pub struct IADLXGPUMetricsSupport1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedGPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub GetGPUUsageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUHotspotTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUFanSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUVoltageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUTotalBoardPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub GetGPUIntakeTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub IsSupportedGPUMemoryTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub GetGPUMemoryTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub IsSupportedNPUFrequency: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub GetNPUFrequencyRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
    pub IsSupportedNPUActivityLevel: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut bool) -> i32,
    pub GetNPUActivityLevelRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport1, *mut i32, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetrics1 { pub vt: *const IADLXGPUMetrics1Vtbl }
#[repr(C)]
pub struct IADLXGPUMetrics1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetrics1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetrics1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i64) -> i32,
    pub GPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub GPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
    pub GPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
    pub GPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub GPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub GPUPower: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub GPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub GPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
    pub GPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
    pub GPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
    pub GPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub GPUMemoryTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut f64) -> i32,
    pub NPUFrequency: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
    pub NPUActivityLevel: unsafe extern "system" fn(*mut IADLXGPUMetrics1, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetricsSupport2 { pub vt: *const IADLXGPUMetricsSupport2Vtbl }
#[repr(C)]
pub struct IADLXGPUMetricsSupport2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedGPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub GetGPUUsageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUHotspotTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUFanSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUVoltageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUTotalBoardPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub GetGPUIntakeTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub IsSupportedGPUMemoryTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub GetGPUMemoryTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub IsSupportedNPUFrequency: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub GetNPUFrequencyRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub IsSupportedNPUActivityLevel: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub GetNPUActivityLevelRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUSharedMemory: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut bool) -> i32,
    pub GetGPUSharedMemoryRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport2, *mut i32, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetrics2 { pub vt: *const IADLXGPUMetrics2Vtbl }
#[repr(C)]
pub struct IADLXGPUMetrics2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetrics2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetrics2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i64) -> i32,
    pub GPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub GPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub GPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub GPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub GPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub GPUPower: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub GPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub GPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub GPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub GPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub GPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub GPUMemoryTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut f64) -> i32,
    pub NPUFrequency: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub NPUActivityLevel: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
    pub GPUSharedMemory: unsafe extern "system" fn(*mut IADLXGPUMetrics2, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetricsSupport3 { pub vt: *const IADLXGPUMetricsSupport3Vtbl }
#[repr(C)]
pub struct IADLXGPUMetricsSupport3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupportedGPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub GetGPUUsageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMClockSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUHotspotTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUFanSpeedRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUVRAMRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUVoltageRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUTotalBoardPowerRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub GetGPUIntakeTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub IsSupportedGPUMemoryTemperature: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub GetGPUMemoryTemperatureRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub IsSupportedNPUFrequency: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub GetNPUFrequencyRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub IsSupportedNPUActivityLevel: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub GetNPUActivityLevelRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUSharedMemory: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub GetGPUSharedMemoryRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
    pub IsSupportedGPUFanDuty: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut bool) -> i32,
    pub GetGPUFanDutyRange: unsafe extern "system" fn(*mut IADLXGPUMetricsSupport3, *mut i32, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUMetrics3 { pub vt: *const IADLXGPUMetrics3Vtbl }
#[repr(C)]
pub struct IADLXGPUMetrics3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUMetrics3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUMetrics3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut u16, *mut *mut c_void) -> i32,
    pub TimeStamp: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i64) -> i32,
    pub GPUUsage: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub GPUClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUVRAMClockSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub GPUHotspotTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub GPUPower: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub GPUTotalBoardPower: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub GPUFanSpeed: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUVRAM: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUVoltage: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUIntakeTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub GPUMemoryTemperature: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut f64) -> i32,
    pub NPUFrequency: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub NPUActivityLevel: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUSharedMemory: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
    pub GPUFanDuty: unsafe extern "system" fn(*mut IADLXGPUMetrics3, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXSmartShiftMax { pub vt: *const IADLXSmartShiftMaxVtbl }
#[repr(C)]
pub struct IADLXSmartShiftMaxVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSmartShiftMax) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSmartShiftMax) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSmartShiftMax, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXSmartShiftMax, *mut bool) -> i32,
    pub GetBiasMode: unsafe extern "system" fn(*mut IADLXSmartShiftMax, *mut ADLX_SSM_BIAS_MODE) -> i32,
    pub SetBiasMode: unsafe extern "system" fn(*mut IADLXSmartShiftMax, ADLX_SSM_BIAS_MODE) -> i32,
    pub GetBiasRange: unsafe extern "system" fn(*mut IADLXSmartShiftMax, *mut ADLX_IntRange) -> i32,
    pub GetBias: unsafe extern "system" fn(*mut IADLXSmartShiftMax, *mut i32) -> i32,
    pub SetBias: unsafe extern "system" fn(*mut IADLXSmartShiftMax, i32) -> i32,
}
#[repr(C)]
pub struct IADLXPowerTuningChangedEvent { pub vt: *const IADLXPowerTuningChangedEventVtbl }
#[repr(C)]
pub struct IADLXPowerTuningChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub IsSmartShiftMaxChanged: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXPowerTuningChangedListener { pub vt: *const IADLXPowerTuningChangedListenerVtbl }
#[repr(C)]
pub struct IADLXPowerTuningChangedListenerVtbl {
    pub OnPowerTuningChanged: unsafe extern "system" fn(*mut IADLXPowerTuningChangedListener, *mut IADLXPowerTuningChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXPowerTuningChangedHandling { pub vt: *const IADLXPowerTuningChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXPowerTuningChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXPowerTuningChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXPowerTuningChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXPowerTuningChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddPowerTuningEventListener: unsafe extern "system" fn(*mut IADLXPowerTuningChangedHandling, *mut IADLXPowerTuningChangedListener) -> i32,
    pub RemovePowerTuningEventListener: unsafe extern "system" fn(*mut IADLXPowerTuningChangedHandling, *mut IADLXPowerTuningChangedListener) -> i32,
}
#[repr(C)]
pub struct IADLXPowerTuningServices { pub vt: *const IADLXPowerTuningServicesVtbl }
#[repr(C)]
pub struct IADLXPowerTuningServicesVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXPowerTuningServices) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXPowerTuningServices) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXPowerTuningServices, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerTuningChangedHandling: unsafe extern "system" fn(*mut IADLXPowerTuningServices, *mut *mut IADLXPowerTuningChangedHandling) -> i32,
    pub GetSmartShiftMax: unsafe extern "system" fn(*mut IADLXPowerTuningServices, *mut *mut IADLXSmartShiftMax) -> i32,
}
#[repr(C)]
pub struct IADLXSmartShiftEco { pub vt: *const IADLXSmartShiftEcoVtbl }
#[repr(C)]
pub struct IADLXSmartShiftEcoVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSmartShiftEco) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSmartShiftEco) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSmartShiftEco, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXSmartShiftEco, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXSmartShiftEco, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXSmartShiftEco, bool) -> i32,
    pub IsInactive: unsafe extern "system" fn(*mut IADLXSmartShiftEco, *mut bool) -> i32,
    pub GetInactiveReason: unsafe extern "system" fn(*mut IADLXSmartShiftEco, *mut ADLX_SMARTSHIFT_ECO_INACTIVE_REASON) -> i32,
}
#[repr(C)]
pub struct IADLXGPUConnectChangedEvent { pub vt: *const IADLXGPUConnectChangedEventVtbl }
#[repr(C)]
pub struct IADLXGPUConnectChangedEventVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXChangedEvent) -> ADLX_SYNC_ORIGIN,
    pub GetGPU: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent, *mut *mut IADLXGPU2) -> i32,
    pub IsGPUAppsListChanged: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent) -> bool,
    pub IsGPUPowerChanged: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent) -> bool,
    pub IsGPUPowerChangeError: unsafe extern "system" fn(*mut IADLXGPUConnectChangedEvent, *mut i32) -> bool,
}
#[repr(C)]
pub struct IADLXGPUConnectChangedListener { pub vt: *const IADLXGPUConnectChangedListenerVtbl }
#[repr(C)]
pub struct IADLXGPUConnectChangedListenerVtbl {
    pub OnGPUConnectChanged: unsafe extern "system" fn(*mut IADLXGPUConnectChangedListener, *mut IADLXGPUConnectChangedEvent) -> bool,
}
#[repr(C)]
pub struct IADLXPowerTuningChangedEvent1 { pub vt: *const IADLXPowerTuningChangedEvent1Vtbl }
#[repr(C)]
pub struct IADLXPowerTuningChangedEvent1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent1, *mut u16, *mut *mut c_void) -> i32,
    pub GetOrigin: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent1) -> ADLX_SYNC_ORIGIN,
    pub IsSmartShiftMaxChanged: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent1) -> bool,
    pub IsSmartShiftEcoChanged: unsafe extern "system" fn(*mut IADLXPowerTuningChangedEvent1) -> bool,
}
#[repr(C)]
pub struct IADLXPowerTuningServices1 { pub vt: *const IADLXPowerTuningServices1Vtbl }
#[repr(C)]
pub struct IADLXPowerTuningServices1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXPowerTuningServices1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXPowerTuningServices1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXPowerTuningServices1, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerTuningChangedHandling: unsafe extern "system" fn(*mut IADLXPowerTuningServices1, *mut *mut IADLXPowerTuningChangedHandling) -> i32,
    pub GetSmartShiftMax: unsafe extern "system" fn(*mut IADLXPowerTuningServices1, *mut *mut IADLXSmartShiftMax) -> i32,
    pub GetSmartShiftEco: unsafe extern "system" fn(*mut IADLXPowerTuningServices1, *mut *mut IADLXSmartShiftEco) -> i32,
    pub IsGPUConnectSupported: unsafe extern "system" fn(*mut IADLXPowerTuningServices1, *mut bool) -> i32,
    pub GetGPUConnectGPUs: unsafe extern "system" fn(*mut IADLXPowerTuningServices1, *mut *mut IADLXGPU2List) -> i32,
}
#[repr(C)]
pub struct IADLXSmartAccessMemory { pub vt: *const IADLXSmartAccessMemoryVtbl }
#[repr(C)]
pub struct IADLXSmartAccessMemoryVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSmartAccessMemory) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSmartAccessMemory) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSmartAccessMemory, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXSmartAccessMemory, *mut bool) -> i32,
    pub IsEnabled: unsafe extern "system" fn(*mut IADLXSmartAccessMemory, *mut bool) -> i32,
    pub SetEnabled: unsafe extern "system" fn(*mut IADLXSmartAccessMemory, bool) -> i32,
}
#[repr(C)]
pub struct IADLXGPU { pub vt: *const IADLXGPUVtbl }
#[repr(C)]
pub struct IADLXGPUVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPU) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPU) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPU, *mut u16, *mut *mut c_void) -> i32,
    pub VendorId: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub ASICFamilyType: unsafe extern "system" fn(*mut IADLXGPU, *mut ADLX_ASIC_FAMILY_TYPE) -> i32,
    pub Type: unsafe extern "system" fn(*mut IADLXGPU, *mut ADLX_GPU_TYPE) -> i32,
    pub IsExternal: unsafe extern "system" fn(*mut IADLXGPU, *mut bool) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub DriverPath: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub PNPString: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub HasDesktops: unsafe extern "system" fn(*mut IADLXGPU, *mut bool) -> i32,
    pub TotalVRAM: unsafe extern "system" fn(*mut IADLXGPU, *mut u32) -> i32,
    pub VRAMType: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub BIOSInfo: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char, *mut *mut c_char, *mut *mut c_char) -> i32,
    pub DeviceId: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub RevisionId: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub SubSystemId: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub SubSystemVendorId: unsafe extern "system" fn(*mut IADLXGPU, *mut *mut c_char) -> i32,
    pub UniqueId: unsafe extern "system" fn(*mut IADLXGPU, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPUList { pub vt: *const IADLXGPUListVtbl }
#[repr(C)]
pub struct IADLXGPUListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXGPUList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXGPUList) -> u8,
    pub Begin: unsafe extern "system" fn(*mut IADLXGPUList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXGPUList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXGPUList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXGPUList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXGPUList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXGPUList, *mut IADLXInterface) -> i32,
    pub At_GPUList: unsafe extern "system" fn(*mut IADLXGPUList, u32, *mut *mut IADLXGPU) -> i32,
    pub Add_Back_GPUList: unsafe extern "system" fn(*mut IADLXGPUList, *mut IADLXGPU) -> i32,
}
#[repr(C)]
pub struct IADLXGPUsEventListener { pub vt: *const IADLXGPUsEventListenerVtbl }
#[repr(C)]
pub struct IADLXGPUsEventListenerVtbl {
    pub OnGPUListChanged: unsafe extern "system" fn(*mut IADLXGPUsEventListener, *mut IADLXGPUList) -> bool,
}
#[repr(C)]
pub struct IADLXGPUsChangedHandling { pub vt: *const IADLXGPUsChangedHandlingVtbl }
#[repr(C)]
pub struct IADLXGPUsChangedHandlingVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPUsChangedHandling) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPUsChangedHandling) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPUsChangedHandling, *mut u16, *mut *mut c_void) -> i32,
    pub AddGPUsListEventListener: unsafe extern "system" fn(*mut IADLXGPUsChangedHandling, *mut IADLXGPUsEventListener) -> i32,
    pub RemoveGPUsListEventListener: unsafe extern "system" fn(*mut IADLXGPUsChangedHandling, *mut IADLXGPUsEventListener) -> i32,
}
#[repr(C)]
pub struct IADLXSystem { pub vt: *const IADLXSystemVtbl }
#[repr(C)]
pub struct IADLXSystemVtbl {
    pub GetHybridGraphicsType: unsafe extern "system" fn(*mut IADLXSystem, *mut ADLX_HG_TYPE) -> i32,
    pub GetGPUs: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLXGPUList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystem, *mut u16, *mut *mut c_void) -> i32,
    pub GetDisplaysServices: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLXDisplayServices) -> i32,
    pub GetDesktopsServices: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLXDesktopServices) -> i32,
    pub GetGPUsChangedHandling: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLXGPUsChangedHandling) -> i32,
    pub EnableLog: unsafe extern "system" fn(*mut IADLXSystem, ADLX_LOG_DESTINATION, ADLX_LOG_SEVERITY, *mut IADLXLog, *mut u16) -> i32,
    pub Get3DSettingsServices: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLX3DSettingsServices) -> i32,
    pub GetGPUTuningServices: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLXGPUTuningServices) -> i32,
    pub GetPerformanceMonitoringServices: unsafe extern "system" fn(*mut IADLXSystem, *mut *mut IADLXPerformanceMonitoringServices) -> i32,
    pub TotalSystemRAM: unsafe extern "system" fn(*mut IADLXSystem, *mut u32) -> i32,
    pub GetI2C: unsafe extern "system" fn(*mut IADLXSystem, *mut IADLXGPU, *mut *mut IADLXI2C) -> i32,
}
#[repr(C)]
pub struct IADLMapping { pub vt: *const IADLMappingVtbl }
#[repr(C)]
pub struct IADLMappingVtbl {
    pub GetADLXGPUFromBdf: unsafe extern "system" fn(*mut IADLMapping, i32, i32, i32, *mut *mut IADLXGPU) -> i32,
    pub GetADLXGPUFromAdlAdapterIndex: unsafe extern "system" fn(*mut IADLMapping, i32, *mut *mut IADLXGPU) -> i32,
    pub BdfFromADLXGPU: unsafe extern "system" fn(*mut IADLMapping, *mut IADLXGPU, *mut i32, *mut i32, *mut i32) -> i32,
    pub AdlAdapterIndexFromADLXGPU: unsafe extern "system" fn(*mut IADLMapping, *mut IADLXGPU, *mut i32) -> i32,
    pub GetADLXDisplayFromADLIds: unsafe extern "system" fn(*mut IADLMapping, i32, i32, i32, i32, i32, *mut *mut IADLXDisplay) -> i32,
    pub ADLIdsFromADLXDisplay: unsafe extern "system" fn(*mut IADLMapping, *mut IADLXDisplay, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32) -> i32,
    pub GetADLXDesktopFromADLIds: unsafe extern "system" fn(*mut IADLMapping, i32, i32, i32, i32, i32, *mut *mut IADLXDesktop) -> i32,
    pub ADLIdsFromADLXDesktop: unsafe extern "system" fn(*mut IADLMapping, *mut IADLXDesktop, *mut i32, *mut i32, *mut i32, *mut i32, *mut i32) -> i32,
}
#[repr(C)]
pub struct IADLXGPU1 { pub vt: *const IADLXGPU1Vtbl }
#[repr(C)]
pub struct IADLXGPU1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPU1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPU1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPU1, *mut u16, *mut *mut c_void) -> i32,
    pub VendorId: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub ASICFamilyType: unsafe extern "system" fn(*mut IADLXGPU1, *mut ADLX_ASIC_FAMILY_TYPE) -> i32,
    pub Type: unsafe extern "system" fn(*mut IADLXGPU1, *mut ADLX_GPU_TYPE) -> i32,
    pub IsExternal: unsafe extern "system" fn(*mut IADLXGPU1, *mut bool) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub DriverPath: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub PNPString: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub HasDesktops: unsafe extern "system" fn(*mut IADLXGPU1, *mut bool) -> i32,
    pub TotalVRAM: unsafe extern "system" fn(*mut IADLXGPU1, *mut u32) -> i32,
    pub VRAMType: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub BIOSInfo: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char, *mut *mut c_char, *mut *mut c_char) -> i32,
    pub DeviceId: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub RevisionId: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub SubSystemId: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub SubSystemVendorId: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
    pub UniqueId: unsafe extern "system" fn(*mut IADLXGPU1, *mut i32) -> i32,
    pub PCIBusType: unsafe extern "system" fn(*mut IADLXGPU1, *mut ADLX_PCI_BUS_TYPE) -> i32,
    pub PCIBusLaneWidth: unsafe extern "system" fn(*mut IADLXGPU1, *mut u32) -> i32,
    pub MultiGPUMode: unsafe extern "system" fn(*mut IADLXGPU1, *mut ADLX_MGPU_MODE) -> i32,
    pub ProductName: unsafe extern "system" fn(*mut IADLXGPU1, *mut *mut c_char) -> i32,
}
#[repr(C)]
pub struct IADLXSystem1 { pub vt: *const IADLXSystem1Vtbl }
#[repr(C)]
pub struct IADLXSystem1Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystem1) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystem1) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystem1, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerTuningServices: unsafe extern "system" fn(*mut IADLXSystem1, *mut *mut IADLXPowerTuningServices) -> i32,
}
#[repr(C)]
pub struct IADLXGPU2 { pub vt: *const IADLXGPU2Vtbl }
#[repr(C)]
pub struct IADLXGPU2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPU2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPU2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPU2, *mut u16, *mut *mut c_void) -> i32,
    pub VendorId: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub ASICFamilyType: unsafe extern "system" fn(*mut IADLXGPU2, *mut ADLX_ASIC_FAMILY_TYPE) -> i32,
    pub Type: unsafe extern "system" fn(*mut IADLXGPU2, *mut ADLX_GPU_TYPE) -> i32,
    pub IsExternal: unsafe extern "system" fn(*mut IADLXGPU2, *mut bool) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub DriverPath: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub PNPString: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub HasDesktops: unsafe extern "system" fn(*mut IADLXGPU2, *mut bool) -> i32,
    pub TotalVRAM: unsafe extern "system" fn(*mut IADLXGPU2, *mut u32) -> i32,
    pub VRAMType: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub BIOSInfo: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char, *mut *mut c_char, *mut *mut c_char) -> i32,
    pub DeviceId: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub RevisionId: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub SubSystemId: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub SubSystemVendorId: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub UniqueId: unsafe extern "system" fn(*mut IADLXGPU2, *mut i32) -> i32,
    pub PCIBusType: unsafe extern "system" fn(*mut IADLXGPU2, *mut ADLX_PCI_BUS_TYPE) -> i32,
    pub PCIBusLaneWidth: unsafe extern "system" fn(*mut IADLXGPU2, *mut u32) -> i32,
    pub MultiGPUMode: unsafe extern "system" fn(*mut IADLXGPU2, *mut ADLX_MGPU_MODE) -> i32,
    pub ProductName: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub IsPowerOff: unsafe extern "system" fn(*mut IADLXGPU2, *mut bool) -> i32,
    pub PowerOn: unsafe extern "system" fn(*mut IADLXGPU2) -> i32,
    pub StartPowerOff: unsafe extern "system" fn(*mut IADLXGPU2, *mut IADLXGPUConnectChangedListener, i32) -> i32,
    pub AbortPowerOff: unsafe extern "system" fn(*mut IADLXGPU2) -> i32,
    pub IsSupportedApplicationList: unsafe extern "system" fn(*mut IADLXGPU2, *mut bool) -> i32,
    pub GetApplications: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut IADLXApplicationList) -> i32,
    pub AMDSoftwareReleaseDate: unsafe extern "system" fn(*mut IADLXGPU2, *mut u32, *mut u32, *mut u32) -> i32,
    pub AMDSoftwareEdition: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub AMDSoftwareVersion: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub DriverVersion: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub AMDWindowsDriverVersion: unsafe extern "system" fn(*mut IADLXGPU2, *mut *mut c_char) -> i32,
    pub LUID: unsafe extern "system" fn(*mut IADLXGPU2, *mut ADLX_LUID) -> i32,
}
#[repr(C)]
pub struct IADLXGPU2List { pub vt: *const IADLXGPU2ListVtbl }
#[repr(C)]
pub struct IADLXGPU2ListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPU2List) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPU2List) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPU2List, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXGPU2List) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXGPU2List) -> u8,
    pub Begin: unsafe extern "system" fn(*mut IADLXGPU2List) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXGPU2List) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXGPU2List, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXGPU2List) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXGPU2List) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXGPU2List, *mut IADLXInterface) -> i32,
    pub At_GPU2List: unsafe extern "system" fn(*mut IADLXGPU2List, u32, *mut *mut IADLXGPU2) -> i32,
    pub Add_Back_GPU2List: unsafe extern "system" fn(*mut IADLXGPU2List, *mut IADLXGPU2) -> i32,
}
#[repr(C)]
pub struct IADLXSystem2 { pub vt: *const IADLXSystem2Vtbl }
#[repr(C)]
pub struct IADLXSystem2Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystem2) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystem2) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystem2, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerTuningServices: unsafe extern "system" fn(*mut IADLXSystem2, *mut *mut IADLXPowerTuningServices) -> i32,
    pub GetMultimediaServices: unsafe extern "system" fn(*mut IADLXSystem2, *mut *mut IADLXMultimediaServices) -> i32,
    pub GetGPUAppsListChangedHandling: unsafe extern "system" fn(*mut IADLXSystem2, *mut *mut IADLXGPUAppsListChangedHandling) -> i32,
}
#[repr(C)]
pub struct IADLXGPUStressTestFinishedListener { pub vt: *const IADLXGPUStressTestFinishedListenerVtbl }
#[repr(C)]
pub struct IADLXGPUStressTestFinishedListenerVtbl {
    pub OnGPUStressTestFinished: unsafe extern "system" fn(*mut IADLXGPUStressTestFinishedListener, *mut IADLXGPU3, bool) -> bool,
}
#[repr(C)]
pub struct IADLXGPU3 { pub vt: *const IADLXGPU3Vtbl }
#[repr(C)]
pub struct IADLXGPU3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXGPU3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXGPU3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXGPU3, *mut u16, *mut *mut c_void) -> i32,
    pub VendorId: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub ASICFamilyType: unsafe extern "system" fn(*mut IADLXGPU3, *mut ADLX_ASIC_FAMILY_TYPE) -> i32,
    pub Type: unsafe extern "system" fn(*mut IADLXGPU3, *mut ADLX_GPU_TYPE) -> i32,
    pub IsExternal: unsafe extern "system" fn(*mut IADLXGPU3, *mut bool) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub DriverPath: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub PNPString: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub HasDesktops: unsafe extern "system" fn(*mut IADLXGPU3, *mut bool) -> i32,
    pub TotalVRAM: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub VRAMType: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub BIOSInfo: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char, *mut *mut c_char, *mut *mut c_char) -> i32,
    pub DeviceId: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub RevisionId: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub SubSystemId: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub SubSystemVendorId: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub UniqueId: unsafe extern "system" fn(*mut IADLXGPU3, *mut i32) -> i32,
    pub PCIBusType: unsafe extern "system" fn(*mut IADLXGPU3, *mut ADLX_PCI_BUS_TYPE) -> i32,
    pub PCIBusLaneWidth: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub MultiGPUMode: unsafe extern "system" fn(*mut IADLXGPU3, *mut ADLX_MGPU_MODE) -> i32,
    pub ProductName: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub IsPowerOff: unsafe extern "system" fn(*mut IADLXGPU3, *mut bool) -> i32,
    pub PowerOn: unsafe extern "system" fn(*mut IADLXGPU3) -> i32,
    pub StartPowerOff: unsafe extern "system" fn(*mut IADLXGPU3, *mut IADLXGPUConnectChangedListener, i32) -> i32,
    pub AbortPowerOff: unsafe extern "system" fn(*mut IADLXGPU3) -> i32,
    pub IsSupportedApplicationList: unsafe extern "system" fn(*mut IADLXGPU3, *mut bool) -> i32,
    pub GetApplications: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut IADLXApplicationList) -> i32,
    pub AMDSoftwareReleaseDate: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32, *mut u32, *mut u32) -> i32,
    pub AMDSoftwareEdition: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub AMDSoftwareVersion: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub DriverVersion: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub AMDWindowsDriverVersion: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub LUID: unsafe extern "system" fn(*mut IADLXGPU3, *mut ADLX_LUID) -> i32,
    pub MicroArchitecture: unsafe extern "system" fn(*mut IADLXGPU3, *mut *mut c_char) -> i32,
    pub HighestVRAMBandwidth: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub InvisibleVRAM: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub VisibleVRAM: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub VRAMVendorRevId: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub VRAMBandwidth: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub VRAMBitRate: unsafe extern "system" fn(*mut IADLXGPU3, *mut u32) -> i32,
    pub IsSupportedStressTest: unsafe extern "system" fn(*mut IADLXGPU3, *mut bool) -> i32,
    pub StartStressTest: unsafe extern "system" fn(*mut IADLXGPU3, *mut IADLXGPUStressTestFinishedListener, u32) -> i32,
}
#[repr(C)]
pub struct IADLXVariableGraphicsMemoryOption { pub vt: *const IADLXVariableGraphicsMemoryOptionVtbl }
#[repr(C)]
pub struct IADLXVariableGraphicsMemoryOptionVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption, *mut u16, *mut *mut c_void) -> i32,
    pub Name: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption, *mut *mut c_char) -> i32,
    pub Mode: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption, *mut ADLX_VARIABLE_GRAPHICS_MEMORY_MODE) -> i32,
    pub MemoryCarved: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption, *mut f64) -> i32,
    pub MemoryRemaining: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOption, *mut f64) -> i32,
}
#[repr(C)]
pub struct IADLXVariableGraphicsMemoryOptionList { pub vt: *const IADLXVariableGraphicsMemoryOptionListVtbl }
#[repr(C)]
pub struct IADLXVariableGraphicsMemoryOptionListVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList, *mut u16, *mut *mut c_void) -> i32,
    pub Size: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> u32,
    pub Empty: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> bool,
    pub Begin: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> u32,
    pub End: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> u32,
    pub At: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList, u32, *mut *mut IADLXInterface) -> i32,
    pub Clear: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> i32,
    pub Remove_Back: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList) -> i32,
    pub Add_Back: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList, *mut IADLXInterface) -> i32,
    pub At_OptionList: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList, u32, *mut *mut IADLXVariableGraphicsMemoryOption) -> i32,
    pub Add_Back_OptionList: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemoryOptionList, *mut IADLXVariableGraphicsMemoryOption) -> i32,
}
#[repr(C)]
pub struct IADLXVariableGraphicsMemory { pub vt: *const IADLXVariableGraphicsMemoryVtbl }
#[repr(C)]
pub struct IADLXVariableGraphicsMemoryVtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory, *mut u16, *mut *mut c_void) -> i32,
    pub IsSupported: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory, *mut bool) -> i32,
    pub GetDefaultOption: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory, *mut *mut IADLXVariableGraphicsMemoryOption) -> i32,
    pub GetOption: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory, *mut *mut IADLXVariableGraphicsMemoryOption) -> i32,
    pub GetAvailableOptions: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory, *mut *mut IADLXVariableGraphicsMemoryOptionList) -> i32,
    pub SetOption: unsafe extern "system" fn(*mut IADLXVariableGraphicsMemory, *mut IADLXVariableGraphicsMemoryOption) -> i32,
}
#[repr(C)]
pub struct IADLXSystem3 { pub vt: *const IADLXSystem3Vtbl }
#[repr(C)]
pub struct IADLXSystem3Vtbl {
    pub Acquire: unsafe extern "system" fn(*mut IADLXSystem3) -> i32,
    pub Release: unsafe extern "system" fn(*mut IADLXSystem3) -> i32,
    pub QueryInterface: unsafe extern "system" fn(*mut IADLXSystem3, *mut u16, *mut *mut c_void) -> i32,
    pub GetPowerTuningServices: unsafe extern "system" fn(*mut IADLXSystem3, *mut *mut IADLXPowerTuningServices) -> i32,
    pub GetMultimediaServices: unsafe extern "system" fn(*mut IADLXSystem3, *mut *mut IADLXMultimediaServices) -> i32,
    pub GetGPUAppsListChangedHandling: unsafe extern "system" fn(*mut IADLXSystem3, *mut *mut IADLXGPUAppsListChangedHandling) -> i32,
    pub GetVariableGraphicsMemory: unsafe extern "system" fn(*mut IADLXSystem3, *mut *mut IADLXVariableGraphicsMemory) -> i32,
}
impl super::Interface for IADLXInterface { const IID: &'static str = "IADLXInterface"; }
impl super::Interface for IADLX3DAntiLag { const IID: &'static str = "IADLX3DAntiLag"; }
impl super::Interface for IADLX3DAntiLag1 { const IID: &'static str = "IADLX3DAntiLag1"; }
impl super::Interface for IADLX3DChill { const IID: &'static str = "IADLX3DChill"; }
impl super::Interface for IADLX3DBoost { const IID: &'static str = "IADLX3DBoost"; }
impl super::Interface for IADLX3DImageSharpening { const IID: &'static str = "IADLX3DImageSharpening"; }
impl super::Interface for IADLX3DEnhancedSync { const IID: &'static str = "IADLX3DEnhancedSync"; }
impl super::Interface for IADLX3DWaitForVerticalRefresh { const IID: &'static str = "IADLX3DWaitForVerticalRefresh"; }
impl super::Interface for IADLX3DFrameRateTargetControl { const IID: &'static str = "IADLX3DFrameRateTargetControl"; }
impl super::Interface for IADLX3DAntiAliasing { const IID: &'static str = "IADLX3DAntiAliasing"; }
impl super::Interface for IADLX3DMorphologicalAntiAliasing { const IID: &'static str = "IADLX3DMorphologicalAntiAliasing"; }
impl super::Interface for IADLX3DAnisotropicFiltering { const IID: &'static str = "IADLX3DAnisotropicFiltering"; }
impl super::Interface for IADLX3DTessellation { const IID: &'static str = "IADLX3DTessellation"; }
impl super::Interface for IADLX3DRadeonSuperResolution { const IID: &'static str = "IADLX3DRadeonSuperResolution"; }
impl super::Interface for IADLX3DResetShaderCache { const IID: &'static str = "IADLX3DResetShaderCache"; }
impl super::Interface for IADLX3DSettingsChangedEvent { const IID: &'static str = "IADLX3DSettingsChangedEvent"; }
impl super::Interface for IADLX3DSettingsChangedHandling { const IID: &'static str = "IADLX3DSettingsChangedHandling"; }
impl super::Interface for IADLX3DSettingsServices { const IID: &'static str = "IADLX3DSettingsServices"; }
impl super::Interface for IADLX3DAMDFluidMotionFrames { const IID: &'static str = "IADLX3DAMDFluidMotionFrames"; }
impl super::Interface for IADLX3DSettingsServices1 { const IID: &'static str = "IADLX3DSettingsServices1"; }
impl super::Interface for IADLX3DSettingsChangedEvent1 { const IID: &'static str = "IADLX3DSettingsChangedEvent1"; }
impl super::Interface for IADLX3DImageSharpenDesktop { const IID: &'static str = "IADLX3DImageSharpenDesktop"; }
impl super::Interface for IADLX3DSettingsServices2 { const IID: &'static str = "IADLX3DSettingsServices2"; }
impl super::Interface for IADLX3DSettingsChangedEvent2 { const IID: &'static str = "IADLX3DSettingsChangedEvent2"; }
impl super::Interface for IADLX3DAMDFluidMotionFrames1 { const IID: &'static str = "IADLX3DAMDFluidMotionFrames1"; }
impl super::Interface for IADLX3DFidelityFXSuperResolution { const IID: &'static str = "IADLX3DFidelityFXSuperResolution"; }
impl super::Interface for IADLX3DFidelityFXFrameGenUpgradeRatioOption { const IID: &'static str = "IADLX3DFidelityFXFrameGenUpgradeRatioOption"; }
impl super::Interface for IADLX3DFidelityFXFrameGenUpgradeRatioOptionList { const IID: &'static str = "IADLX3DFidelityFXFrameGenUpgradeRatioOptionList"; }
impl super::Interface for IADLX3DFidelityFXFrameGenUpgrade { const IID: &'static str = "IADLX3DFidelityFXFrameGenUpgrade"; }
impl super::Interface for IADLX3DSettingsServices3 { const IID: &'static str = "IADLX3DSettingsServices3"; }
impl super::Interface for IADLX3DSettingsChangedEvent3 { const IID: &'static str = "IADLX3DSettingsChangedEvent3"; }
impl super::Interface for IADLXApplication { const IID: &'static str = "IADLXApplication"; }
impl super::Interface for IADLXApplicationList { const IID: &'static str = "IADLXApplicationList"; }
impl super::Interface for IADLXGPUAppsListChangedHandling { const IID: &'static str = "IADLXGPUAppsListChangedHandling"; }
impl super::Interface for IADLXChangedEvent { const IID: &'static str = "IADLXChangedEvent"; }
impl super::Interface for IADLXList { const IID: &'static str = "IADLXList"; }
impl super::Interface for IADLXDesktop { const IID: &'static str = "IADLXDesktop"; }
impl super::Interface for IADLXEyefinityDesktop { const IID: &'static str = "IADLXEyefinityDesktop"; }
impl super::Interface for IADLXDesktopList { const IID: &'static str = "IADLXDesktopList"; }
impl super::Interface for IADLXDesktopChangedHandling { const IID: &'static str = "IADLXDesktopChangedHandling"; }
impl super::Interface for IADLXSimpleEyefinity { const IID: &'static str = "IADLXSimpleEyefinity"; }
impl super::Interface for IADLXDesktopServices { const IID: &'static str = "IADLXDesktopServices"; }
impl super::Interface for IADLXDisplay3DLUT { const IID: &'static str = "IADLXDisplay3DLUT"; }
impl super::Interface for IADLXDisplayGamma { const IID: &'static str = "IADLXDisplayGamma"; }
impl super::Interface for IADLXDisplayGamut { const IID: &'static str = "IADLXDisplayGamut"; }
impl super::Interface for IADLXDisplay { const IID: &'static str = "IADLXDisplay"; }
impl super::Interface for IADLXDisplayList { const IID: &'static str = "IADLXDisplayList"; }
impl super::Interface for IADLXDisplayGamutChangedEvent { const IID: &'static str = "IADLXDisplayGamutChangedEvent"; }
impl super::Interface for IADLXDisplayGammaChangedEvent { const IID: &'static str = "IADLXDisplayGammaChangedEvent"; }
impl super::Interface for IADLXDisplay3DLUTChangedEvent { const IID: &'static str = "IADLXDisplay3DLUTChangedEvent"; }
impl super::Interface for IADLXDisplaySettingsChangedEvent { const IID: &'static str = "IADLXDisplaySettingsChangedEvent"; }
impl super::Interface for IADLXDisplayChangedHandling { const IID: &'static str = "IADLXDisplayChangedHandling"; }
impl super::Interface for IADLXDisplayServices { const IID: &'static str = "IADLXDisplayServices"; }
impl super::Interface for IADLXDisplayServices1 { const IID: &'static str = "IADLXDisplayServices1"; }
impl super::Interface for IADLXDisplaySettingsChangedEvent1 { const IID: &'static str = "IADLXDisplaySettingsChangedEvent1"; }
impl super::Interface for IADLXDisplayServices2 { const IID: &'static str = "IADLXDisplayServices2"; }
impl super::Interface for IADLXDisplaySettingsChangedEvent2 { const IID: &'static str = "IADLXDisplaySettingsChangedEvent2"; }
impl super::Interface for IADLXDisplayServices3 { const IID: &'static str = "IADLXDisplayServices3"; }
impl super::Interface for IADLXDisplaySettingsChangedEvent3 { const IID: &'static str = "IADLXDisplaySettingsChangedEvent3"; }
impl super::Interface for IADLXDisplayFreeSync { const IID: &'static str = "IADLXDisplayFreeSync"; }
impl super::Interface for IADLXDisplayVSR { const IID: &'static str = "IADLXDisplayVSR"; }
impl super::Interface for IADLXDisplayGPUScaling { const IID: &'static str = "IADLXDisplayGPUScaling"; }
impl super::Interface for IADLXDisplayScalingMode { const IID: &'static str = "IADLXDisplayScalingMode"; }
impl super::Interface for IADLXDisplayIntegerScaling { const IID: &'static str = "IADLXDisplayIntegerScaling"; }
impl super::Interface for IADLXDisplayColorDepth { const IID: &'static str = "IADLXDisplayColorDepth"; }
impl super::Interface for IADLXDisplayPixelFormat { const IID: &'static str = "IADLXDisplayPixelFormat"; }
impl super::Interface for IADLXDisplayCustomColor { const IID: &'static str = "IADLXDisplayCustomColor"; }
impl super::Interface for IADLXDisplayHDCP { const IID: &'static str = "IADLXDisplayHDCP"; }
impl super::Interface for IADLXDisplayResolution { const IID: &'static str = "IADLXDisplayResolution"; }
impl super::Interface for IADLXDisplayResolutionList { const IID: &'static str = "IADLXDisplayResolutionList"; }
impl super::Interface for IADLXDisplayCustomResolution { const IID: &'static str = "IADLXDisplayCustomResolution"; }
impl super::Interface for IADLXDisplayVariBright { const IID: &'static str = "IADLXDisplayVariBright"; }
impl super::Interface for IADLXDisplayVariBright1 { const IID: &'static str = "IADLXDisplayVariBright1"; }
impl super::Interface for IADLXDisplayConnectivityExperience { const IID: &'static str = "IADLXDisplayConnectivityExperience"; }
impl super::Interface for IADLXDisplayBlanking { const IID: &'static str = "IADLXDisplayBlanking"; }
impl super::Interface for IADLXDisplayDynamicRefreshRateControl { const IID: &'static str = "IADLXDisplayDynamicRefreshRateControl"; }
impl super::Interface for IADLXDisplayFreeSyncColorAccuracy { const IID: &'static str = "IADLXDisplayFreeSyncColorAccuracy"; }
impl super::Interface for IADLXGPUAutoTuningCompleteEvent { const IID: &'static str = "IADLXGPUAutoTuningCompleteEvent"; }
impl super::Interface for IADLXGPUAutoTuning { const IID: &'static str = "IADLXGPUAutoTuning"; }
impl super::Interface for IADLXManualFanTuningState { const IID: &'static str = "IADLXManualFanTuningState"; }
impl super::Interface for IADLXManualFanTuningStateList { const IID: &'static str = "IADLXManualFanTuningStateList"; }
impl super::Interface for IADLXManualFanTuning { const IID: &'static str = "IADLXManualFanTuning"; }
impl super::Interface for IADLXManualFanTuning1 { const IID: &'static str = "IADLXManualFanTuning1"; }
impl super::Interface for IADLXManualGraphicsTuning1 { const IID: &'static str = "IADLXManualGraphicsTuning1"; }
impl super::Interface for IADLXManualGraphicsTuning2 { const IID: &'static str = "IADLXManualGraphicsTuning2"; }
impl super::Interface for IADLXManualGraphicsTuning2_1 { const IID: &'static str = "IADLXManualGraphicsTuning2_1"; }
impl super::Interface for IADLXManualPowerTuning { const IID: &'static str = "IADLXManualPowerTuning"; }
impl super::Interface for IADLXManualPowerTuning1 { const IID: &'static str = "IADLXManualPowerTuning1"; }
impl super::Interface for IADLXManualVRAMTuning1 { const IID: &'static str = "IADLXManualVRAMTuning1"; }
impl super::Interface for IADLXManualVRAMTuning2 { const IID: &'static str = "IADLXManualVRAMTuning2"; }
impl super::Interface for IADLXManualVRAMTuning2_1 { const IID: &'static str = "IADLXManualVRAMTuning2_1"; }
impl super::Interface for IADLXGPUPresetTuning { const IID: &'static str = "IADLXGPUPresetTuning"; }
impl super::Interface for IADLXManualTuningState { const IID: &'static str = "IADLXManualTuningState"; }
impl super::Interface for IADLXMemoryTimingDescription { const IID: &'static str = "IADLXMemoryTimingDescription"; }
impl super::Interface for IADLXManualTuningStateList { const IID: &'static str = "IADLXManualTuningStateList"; }
impl super::Interface for IADLXMemoryTimingDescriptionList { const IID: &'static str = "IADLXMemoryTimingDescriptionList"; }
impl super::Interface for IADLXGPUTuningChangedEvent { const IID: &'static str = "IADLXGPUTuningChangedEvent"; }
impl super::Interface for IADLXGPUTuningChangedHandling { const IID: &'static str = "IADLXGPUTuningChangedHandling"; }
impl super::Interface for IADLXGPUTuningServices { const IID: &'static str = "IADLXGPUTuningServices"; }
impl super::Interface for IADLXGPUTuningServices1 { const IID: &'static str = "IADLXGPUTuningServices1"; }
impl super::Interface for IADLXGPUTuningChangedEvent1 { const IID: &'static str = "IADLXGPUTuningChangedEvent1"; }
impl super::Interface for IADLXI2C { const IID: &'static str = "IADLXI2C"; }
impl super::Interface for IADLXLog { const IID: &'static str = "IADLXLog"; }
impl super::Interface for IADLXVideoUpscale { const IID: &'static str = "IADLXVideoUpscale"; }
impl super::Interface for IADLXVideoSuperResolution { const IID: &'static str = "IADLXVideoSuperResolution"; }
impl super::Interface for IADLXMultimediaChangedEvent { const IID: &'static str = "IADLXMultimediaChangedEvent"; }
impl super::Interface for IADLXMultimediaChangedHandling { const IID: &'static str = "IADLXMultimediaChangedHandling"; }
impl super::Interface for IADLXMultimediaServices { const IID: &'static str = "IADLXMultimediaServices"; }
impl super::Interface for IADLXGPUMetricsSupport { const IID: &'static str = "IADLXGPUMetricsSupport"; }
impl super::Interface for IADLXSystemMetricsSupport { const IID: &'static str = "IADLXSystemMetricsSupport"; }
impl super::Interface for IADLXGPUMetrics { const IID: &'static str = "IADLXGPUMetrics"; }
impl super::Interface for IADLXGPUMetricsList { const IID: &'static str = "IADLXGPUMetricsList"; }
impl super::Interface for IADLXSystemMetrics { const IID: &'static str = "IADLXSystemMetrics"; }
impl super::Interface for IADLXSystemMetricsList { const IID: &'static str = "IADLXSystemMetricsList"; }
impl super::Interface for IADLXFPS { const IID: &'static str = "IADLXFPS"; }
impl super::Interface for IADLXFPSList { const IID: &'static str = "IADLXFPSList"; }
impl super::Interface for IADLXAllMetrics { const IID: &'static str = "IADLXAllMetrics"; }
impl super::Interface for IADLXAllMetricsList { const IID: &'static str = "IADLXAllMetricsList"; }
impl super::Interface for IADLXPerformanceMonitoringServices { const IID: &'static str = "IADLXPerformanceMonitoringServices"; }
impl super::Interface for IADLXSystemMetricsSupport1 { const IID: &'static str = "IADLXSystemMetricsSupport1"; }
impl super::Interface for IADLXSystemMetrics1 { const IID: &'static str = "IADLXSystemMetrics1"; }
impl super::Interface for IADLXGPUMetricsSupport1 { const IID: &'static str = "IADLXGPUMetricsSupport1"; }
impl super::Interface for IADLXGPUMetrics1 { const IID: &'static str = "IADLXGPUMetrics1"; }
impl super::Interface for IADLXGPUMetricsSupport2 { const IID: &'static str = "IADLXGPUMetricsSupport2"; }
impl super::Interface for IADLXGPUMetrics2 { const IID: &'static str = "IADLXGPUMetrics2"; }
impl super::Interface for IADLXGPUMetricsSupport3 { const IID: &'static str = "IADLXGPUMetricsSupport3"; }
impl super::Interface for IADLXGPUMetrics3 { const IID: &'static str = "IADLXGPUMetrics3"; }
impl super::Interface for IADLXSmartShiftMax { const IID: &'static str = "IADLXSmartShiftMax"; }
impl super::Interface for IADLXPowerTuningChangedEvent { const IID: &'static str = "IADLXPowerTuningChangedEvent"; }
impl super::Interface for IADLXPowerTuningChangedHandling { const IID: &'static str = "IADLXPowerTuningChangedHandling"; }
impl super::Interface for IADLXPowerTuningServices { const IID: &'static str = "IADLXPowerTuningServices"; }
impl super::Interface for IADLXSmartShiftEco { const IID: &'static str = "IADLXSmartShiftEco"; }
impl super::Interface for IADLXPowerTuningChangedEvent1 { const IID: &'static str = "IADLXPowerTuningChangedEvent1"; }
impl super::Interface for IADLXPowerTuningServices1 { const IID: &'static str = "IADLXPowerTuningServices1"; }
impl super::Interface for IADLXSmartAccessMemory { const IID: &'static str = "IADLXSmartAccessMemory"; }
impl super::Interface for IADLXGPU { const IID: &'static str = "IADLXGPU"; }
impl super::Interface for IADLXGPUList { const IID: &'static str = "IADLXGPUList"; }
impl super::Interface for IADLXGPUsChangedHandling { const IID: &'static str = "IADLXGPUsChangedHandling"; }
impl super::Interface for IADLXGPU1 { const IID: &'static str = "IADLXGPU1"; }
impl super::Interface for IADLXSystem1 { const IID: &'static str = "IADLXSystem1"; }
impl super::Interface for IADLXGPU2 { const IID: &'static str = "IADLXGPU2"; }
impl super::Interface for IADLXGPU2List { const IID: &'static str = "IADLXGPU2List"; }
impl super::Interface for IADLXSystem2 { const IID: &'static str = "IADLXSystem2"; }
impl super::Interface for IADLXGPU3 { const IID: &'static str = "IADLXGPU3"; }
impl super::Interface for IADLXVariableGraphicsMemoryOption { const IID: &'static str = "IADLXVariableGraphicsMemoryOption"; }
impl super::Interface for IADLXVariableGraphicsMemoryOptionList { const IID: &'static str = "IADLXVariableGraphicsMemoryOptionList"; }
impl super::Interface for IADLXVariableGraphicsMemory { const IID: &'static str = "IADLXVariableGraphicsMemory"; }
impl super::Interface for IADLXSystem3 { const IID: &'static str = "IADLXSystem3"; }
