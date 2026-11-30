//! Phase 3 Milestone 4A — Desktop HDR/SDR Capture Diagnostics & Reference Tone-Mapper (Track B).
//!
//! Documents and verifies the root cause of the observed `dollarkillerx/NexaDesk` HDR black-screen
//! defect (`R16G16B16A16_FLOAT` DXGI duplication vs `B8G8R8A8_UNORM` D3D11 staging/processor surfaces),
//! and provides a deterministic, pure-Rust `R16G16B16A16_FLOAT` linear scRGB -> `B8G8R8A8_UNORM` sRGB
//! tone-mapping converter that preserves SDR bit-for-bit passthrough.
//!
//! Note: Live DXGI capture under Windows HDR has NOT been modified or re-tested in this milestone.

use crate::error::{ErrorCode, HostError};
use serde::{Deserialize, Serialize};

/// Known DXGI surface formats encountered in Windows Desktop Duplication pipelines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DxgiPixelFormat {
    /// Standard 8-bit sRGB/SDR desktop surface (DXGI_FORMAT_B8G8R8A8_UNORM = 87, 4 bytes/pixel).
    B8G8R8A8Unorm,
    /// Windows HDR / Advanced Color linear scRGB surface (DXGI_FORMAT_R16G16B16A16_FLOAT = 10, 8 bytes/pixel).
    R16G16B16A16Float,
    /// 10-bit HDR10 surface (DXGI_FORMAT_R10G10B10A2_UNORM = 24, 4 bytes/pixel).
    R10G10B10A2Unorm,
    /// Other unhandled DXGI format code.
    Unknown(u32),
}

impl DxgiPixelFormat {
    /// Bytes per pixel for tightly packed texture rows.
    pub fn bytes_per_pixel(self) -> Option<usize> {
        match self {
            Self::B8G8R8A8Unorm | Self::R10G10B10A2Unorm => Some(4),
            Self::R16G16B16A16Float => Some(8),
            Self::Unknown(_) => None,
        }
    }

    pub fn is_hdr(self) -> bool {
        matches!(self, Self::R16G16B16A16Float | Self::R10G10B10A2Unorm)
    }
}

/// DXGI color spaces relevant to Windows SDR vs HDR desktop capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DxgiColorSpace {
    /// Standard sRGB (gamma 2.2, BT.709 primaries).
    RgbFullG22NoneP709,
    /// Windows DWM scRGB linear FP16 wide gamut / HDR.
    RgbFullG10NoneP709,
    /// HDR10 ST.2084 PQ BT.2020.
    RgbFullG2084NoneP2020,
    Unknown(u32),
}

/// Format-aware texture/staging cache key fixing upstream `(width, height)`-only cache reuse defects
/// (`capture.rs:202,344`) when Windows HDR toggles on/off at identical resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceCacheKey {
    pub width: u32,
    pub height: u32,
    pub format: DxgiPixelFormat,
    pub color_space: DxgiColorSpace,
}

/// Returns `true` when cached capture/staging textures must be recreated for the incoming frame.
pub fn requires_surface_recreate(
    cached: Option<&SurfaceCacheKey>,
    incoming: &SurfaceCacheKey,
) -> bool {
    match cached {
        Some(prev) => prev != incoming,
        None => true,
    }
}

/// Specific D3D11 / DXGI pipeline defect identified when surface formats mismatch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HdrPipelineDefect {
    pub code: String,
    pub src_format: DxgiPixelFormat,
    pub dst_format: DxgiPixelFormat,
    pub explanation: String,
}

/// Validates whether D3D11 `ID3D11DeviceContext::CopyResource` can succeed between `src` and `dst`.
///
/// Reproduces the exact failure in `dollarkillerx/NexaDesk` (`capture.rs:205` vs `gpu.rs:326-390`)
/// where `R16G16B16A16_FLOAT` (64-bit) copied into `B8G8R8A8_UNORM` (32-bit) silently fails.
pub fn validate_copy_resource_compatibility(
    src: DxgiPixelFormat,
    dst: DxgiPixelFormat,
) -> Result<(), HdrPipelineDefect> {
    if src == dst {
        return Ok(());
    }
    Err(HdrPipelineDefect {
        code: "D3D11_COPYRESOURCE_FORMAT_MISMATCH".to_string(),
        src_format: src,
        dst_format: dst,
        explanation: format!(
            "D3D11 CopyResource silently drops copies when source ({src:?}) and destination ({dst:?}) have incompatible bit-widths/format families; zero-filled destination yields black encoded video (~76 Kbps)."
        ),
    })
}

/// Tone-mapping operator selection for HDR linear scRGB -> SDR sRGB conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HdrToneMapOperator {
    ReinhardExtended,
    AcesFilmicApprox,
}

/// Parameters controlling HDR scRGB (`R16G16B16A16_FLOAT`) to SDR sRGB conversion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HdrToneMapConfig {
    /// Windows scRGB `1.0` equals 80 nits; default SDR paper white in HDR mode is typically ~203 nits.
    pub sdr_white_level_scale: f32,
    /// Highlight shoulder white point in normalized linear units after paper-white scaling.
    pub max_white_point: f32,
    pub operator: HdrToneMapOperator,
}

impl Default for HdrToneMapConfig {
    fn default() -> Self {
        Self {
            // Maps scRGB 1.0 (80 nits) smoothly without crushing midtones while rolling off speculars > 1.0.
            sdr_white_level_scale: 1.0,
            max_white_point: 4.0,
            operator: HdrToneMapOperator::ReinhardExtended,
        }
    }
}

/// Decodes IEEE-754 binary16 (half-float, little-endian bit pattern) into `f32`.
pub fn f16_bits_to_f32(bits: u16) -> f32 {
    let sign = u32::from((bits >> 15) & 0x1) << 31;
    let exp = u32::from((bits >> 10) & 0x1F);
    let mant = u32::from(bits & 0x03FF);

    let f32_bits = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            // Subnormal half-float -> normalize mantissa for IEEE-754 binary32.
            let mut m = mant;
            let mut e = 127 - 15 + 1;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x03FF;
            sign | ((e as u32) << 23) | (m << 13)
        }
    } else if exp == 31 {
        // Inf or NaN
        sign | 0x7F80_0000 | (mant << 13)
    } else {
        let e = exp + (127 - 15);
        sign | (e << 23) | (mant << 13)
    };

    f32::from_bits(f32_bits)
}

/// Applies IEC 61966-2-1 linear -> sRGB gamma transfer and quantizes `[0.0, 1.0]` to `u8`.
pub fn linear_to_srgb_u8(linear: f32) -> u8 {
    if !linear.is_finite() || linear <= 0.0 {
        return 0;
    }
    let c = linear.min(1.0);
    let srgb = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

fn tone_map_scalar(x: f32, cfg: &HdrToneMapConfig) -> f32 {
    if !x.is_finite() || x <= 0.0 {
        return 0.0;
    }
    let scaled = x * cfg.sdr_white_level_scale.max(0.01);
    match cfg.operator {
        HdrToneMapOperator::ReinhardExtended => {
            let w2 = cfg.max_white_point.max(1.0).powi(2);
            (scaled * (1.0 + scaled / w2)) / (1.0 + scaled)
        }
        HdrToneMapOperator::AcesFilmicApprox => {
            // Stephen Hill / Krzysztof Narkowicz fitted ACES curve clamped to [0, 1].
            let a = 2.51;
            let b = 0.03;
            let c = 2.43;
            let d = 0.59;
            let e = 0.14;
            ((scaled * (a * scaled + b)) / (scaled * (c * scaled + d) + e)).clamp(0.0, 1.0)
        }
    }
}

/// Converts a single 8-byte `DXGI_FORMAT_R16G16B16A16_FLOAT` little-endian pixel (`R,G,B,A`)
/// into a 4-byte sRGB `DXGI_FORMAT_B8G8R8A8_UNORM` pixel (`B,G,R,A`).
pub fn tone_map_scrgb_pixel(pixel_8bytes: [u8; 8], cfg: &HdrToneMapConfig) -> [u8; 4] {
    let r_bits = u16::from_le_bytes([pixel_8bytes[0], pixel_8bytes[1]]);
    let g_bits = u16::from_le_bytes([pixel_8bytes[2], pixel_8bytes[3]]);
    let b_bits = u16::from_le_bytes([pixel_8bytes[4], pixel_8bytes[5]]);
    let a_bits = u16::from_le_bytes([pixel_8bytes[6], pixel_8bytes[7]]);

    let r = tone_map_scalar(f16_bits_to_f32(r_bits), cfg);
    let g = tone_map_scalar(f16_bits_to_f32(g_bits), cfg);
    let b = tone_map_scalar(f16_bits_to_f32(b_bits), cfg);
    let a_raw = f16_bits_to_f32(a_bits);
    let a_u8 = if a_raw.is_finite() {
        (a_raw.clamp(0.0, 1.0) * 255.0).round() as u8
    } else {
        255
    };

    [
        linear_to_srgb_u8(b),
        linear_to_srgb_u8(g),
        linear_to_srgb_u8(r),
        a_u8,
    ]
}

/// Converts a captured DXGI row-pitched frame to tightly packed `B8G8R8A8_UNORM` SDR pixels.
///
/// - `B8G8R8A8Unorm` inputs pass through bit-for-bit unchanged (preserving existing SDR behavior).
/// - `R16G16B16A16Float` inputs require full `width * 8` bytes per row and are tone-mapped cleanly.
pub fn convert_frame_to_bgra8_sdr(
    src: &[u8],
    src_format: DxgiPixelFormat,
    width: u32,
    height: u32,
    src_pitch: usize,
    cfg: &HdrToneMapConfig,
) -> Result<Vec<u8>, HostError> {
    let w = width as usize;
    let h = height as usize;
    if w == 0 || h == 0 {
        return Err(HostError::new(
            ErrorCode::InvalidIpcRequest,
            "Frame dimensions must be non-zero",
        ));
    }

    let Some(bpp) = src_format.bytes_per_pixel() else {
        return Err(HostError::new(
            ErrorCode::NotImplemented,
            format!("Unsupported DXGI pixel format {:?}", src_format),
        ));
    };

    let min_row_bytes = w * bpp;
    if src_pitch < min_row_bytes {
        return Err(HostError::new(
            ErrorCode::InvalidIpcRequest,
            format!(
                "Source pitch {src_pitch} is smaller than required {min_row_bytes} bytes for {src_format:?}"
            ),
        ));
    }
    let required_bytes = (h - 1) * src_pitch + min_row_bytes;
    if src.len() < required_bytes {
        return Err(HostError::new(
            ErrorCode::InvalidIpcRequest,
            format!(
                "Source buffer truncated: got {} bytes, need {} bytes for {w}x{h} {:?}",
                src.len(),
                required_bytes,
                src_format
            ),
        ));
    }

    let mut out = vec![0u8; w * h * 4];
    match src_format {
        DxgiPixelFormat::B8G8R8A8Unorm => {
            // Exact SDR passthrough: preserve existing working SDR pipeline untouched.
            for y in 0..h {
                let src_row = &src[y * src_pitch..y * src_pitch + w * 4];
                out[y * w * 4..(y + 1) * w * 4].copy_from_slice(src_row);
            }
            Ok(out)
        }
        DxgiPixelFormat::R16G16B16A16Float => {
            for y in 0..h {
                let row_start = y * src_pitch;
                for x in 0..w {
                    let px_off = row_start + x * 8;
                    let mut raw = [0u8; 8];
                    raw.copy_from_slice(&src[px_off..px_off + 8]);
                    let bgra = tone_map_scrgb_pixel(raw, cfg);
                    let dst_off = (y * w + x) * 4;
                    out[dst_off..dst_off + 4].copy_from_slice(&bgra);
                }
            }
            Ok(out)
        }
        DxgiPixelFormat::R10G10B10A2Unorm | DxgiPixelFormat::Unknown(_) => Err(HostError::new(
            ErrorCode::NotImplemented,
            format!(
                "Format {src_format:?} requires dedicated PQ/10-bit conversion not enabled yet"
            ),
        )),
    }
}
