# Track B — Desktop HDR Capture Root-Cause & Tone-Mapping Report

**Date:** 2026-11-30  
**Upstream Source Inspected:** `.phase2-work/upstream/nexadesk-upstream` (`dollarkillerx/NexaDesk`, commit `1aec0cbb`, `AGPL-3.0-or-later`)  
**Code Status:** **ROOT CAUSE PROVEN IN SOURCE + PURE-RUST REFERENCE CONVERTER & UNIT TESTS ADDED (`crates/host-manager/src/desktop_hdr.rs`); LIVE WINDOWS HDR CAPTURE REMAINS `NOT TESTED` IN MILESTONE 4A.**

> [!NOTE]
> Per Milestone 4A safety constraints, Windows Display HDR settings on the host were NOT modified and upstream `nexa-agent.exe` was NOT altered or re-tested live against an HDR monitor.

---

## 1. Exact Source-Level Root Cause of the `76.0 Kbps` HDR Black Screen

During Phase 2 (`docs/phase-2/DESKTOP_VIEWER_POC_REPORT.md`), streaming with Windows HDR enabled (`AdvancedColorEnabled = 1`) caused Android Chrome (`QC2Comp` AVC decoder) to show a solid black screen (`664.01 fps @ 76.0 Kbps`), whereas SDR worked (`2.2–194.6 Mbps @ ~58 fps`). Direct inspection of the cloned `dollarkillerx/NexaDesk` Rust source reveals **four compounding defects**:

### Defect 1 — Silent D3D11 `CopyResource` Format Mismatch (`gpu.rs` vs `capture.rs`)
- In [capture.rs#L195-L213](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-media/src/windows/capture.rs#L195-L213), `Duplication::keep` creates `latest.texture` matching the desktop output surface's `desc.Format`:
  - **Windows SDR:** `DXGI_FORMAT_B8G8R8A8_UNORM` (32 bits/pixel, 4 bytes/pixel)
  - **Windows HDR (Advanced Color):** `DXGI_FORMAT_R16G16B16A16_FLOAT` (64 bits/pixel, 8 bytes/pixel, linear FP16 scRGB)
- In [gpu.rs#L326-L339](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-media/src/windows/gpu.rs#L326-L339), `GpuConverter::new` hardcodes BOTH `desktop` and `composed` input textures as **`DXGI_FORMAT_B8G8R8A8_UNORM`**:
  ```rust
  let desktop = texture(device, source.0, source.1, DXGI_FORMAT_B8G8R8A8_UNORM, Kind::Target)?;
  ```
- In [gpu.rs#L387-L390](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-media/src/windows/gpu.rs#L387-L390), `GpuConverter::take` executes:
  ```rust
  unsafe { self.context.CopyResource(&self.desktop, frame) };
  ```
  Per Direct3D 11 semantics, `CopyResource` between incompatible formats (`DXGI_FORMAT_R16G16B16A16_FLOAT` vs `DXGI_FORMAT_B8G8R8A8_UNORM`) **silently no-ops and returns void**. `self.desktop` remains all-zeros (`0x00`), which `VideoProcessorBlt` turns into pure black BT.709 `NV12` (`Y=16, UV=128`), compressing cleanly to ~76 Kbps black P-frames.

### Defect 2 — Hardcoded sRGB Input Color Space (`gpu.rs#L285-L294`)
- `GpuConverter::new` calls `VideoProcessorSetStreamColorSpace1(&processor, 0, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709)` regardless of whether the duplicated frame is `RGB_FULL_G22_NONE_P709` (SDR sRGB) or `RGB_FULL_G10_NONE_P709` (Windows scRGB HDR FP16) / `RGB_FULL_G2084_NONE_P2020` (PQ HDR10), so even if a format mismatch didn't drop the frame, linear FP16 luminance > `1.0` would lack scRGB/HDR tone-mapping.

### Defect 3 — Broken CPU Fallback Stride & Pixel Interpretation (`capture.rs#L392-L410`, `convert.rs#L103-L148`)
- Even when falling back from GPU to CPU (`DxgiCapturer::read`), `capture.rs` lines 402-408 hardcode `4` bytes per pixel:
  ```rust
  self.pixels.resize(w * h * 4, 0);
  ...
  let row = std::slice::from_raw_parts(base.add(y * pitch), w * 4);
  ```
  On an 8-byte/pixel `R16G16B16A16_FLOAT` surface (`width * 8` active bytes), this truncates the right half of every scanline and feeds raw IEEE-754 `f16` R/G bytes directly into [convert.rs#L103](file:///D:/NexaDesk-/NexaDesk-Phase1-STARTER-KIT/NexaDesk/.phase2-work/upstream/nexadesk-upstream/crates/nexa-media/src/convert.rs#L103) (`bgra_to_nv12`), which assumes `B,G,R,A` 8-bit sRGB channels!

### Defect 4 — Stale Texture Cache on Format Toggle Without Resolution Change (`capture.rs#L202`, `L344`)
- Both `Duplication::keep` (`Some(d) if d.size == size => d`) and `DxgiCapturer::staging` (`if let Some((t, sw, sh)) = &self.staging && (*sw, *sh) == (w, h)`) cache textures keyed only by `(width, height)` without comparing `desc.Format`, causing stale surfaces if Windows HDR is toggled at the same resolution. (Similarly, `GpuConverter::compose` lines 454-500 hardcode `B8G8R8A8_UNORM` cursor staging.)

---

## 2. SDR vs HDR Handling Specification & Implemented Reference Module

Implemented in **`crates/host-manager/src/desktop_hdr.rs`**:
- **`validate_copy_resource_compatibility(src, dst)`:** Reproduces and detects `D3D11_COPYRESOURCE_FORMAT_MISMATCH` (`R16G16B16A16Float` -> `B8G8R8A8Unorm`), while allowing matching `B8G8R8A8Unorm` surfaces.
- **`convert_frame_to_bgra8_sdr(src, src_format, width, height, src_pitch, cfg)`:**
  - **SDR (`B8G8R8A8Unorm`):** Bit-for-bit passthrough copy; **zero modification to existing working SDR rendering**.
  - **HDR (`R16G16B16A16Float`):** Enforces full `width * 8` byte minimum pitch (rejecting truncated 4-bpp buffers), decodes 4x IEEE-754 `f16` little-endian channels (`R,G,B,A`), applies extended Reinhard (`HdrToneMapOperator::ReinhardExtended`) or fitted ACES Filmic (`AcesFilmicApprox`) highlight rolloff, applies IEC 61966-2-1 sRGB OETF transfer (`linear_to_srgb_u8`), clamps `NaN`/`±Inf`/negative scRGB values safely, clamps alpha `[0, 255]`, and swizzles `RGBA -> BGRA`.

### Verified Unit Test Coverage (`crates/host-manager/tests/milestone4a_tests.rs` & `tests/desktop_pipeline_tests.rs`)
- `track_b_detects_copyresource_mismatch_and_tone_maps_hdr_without_breaking_sdr`: **PASS** (reproduces `CopyResource` mismatch error, verifies FP16 decode, preserves HDR highlight rolloff & paper-white neutrality, clamps NaN/Inf cleanly, rejects 4-bpp truncated HDR row pitch, and confirms bit-exact SDR `B8G8R8A8Unorm` passthrough).
- **Task C Cache Invalidation Fix (`SurfaceCacheKey`, `DxgiColorSpace`, `requires_surface_recreate` in `desktop_hdr.rs`):** Prevents Defect 4 (reusing stale `B8G8R8A8_UNORM` textures when Windows HDR / Advanced Color is toggled while keeping resolution `1920x1080` unchanged). Verified by `desktop_hdr_surface_cache_invalidates_on_format_or_colorspace_toggle` in `tests/desktop_pipeline_tests.rs`.
- **Live Windows HDR display test status:** **`PENDING USER RUN` / `NOT TESTED`** (Windows Display HDR / Auto HDR settings on this host were NOT mutated by automation).

---

## 3. Live Physical HDR Monitor Validation Procedure (`PENDING USER RUN`)

When you are ready to physically validate Desktop Mode under Windows HDR without interfering with Gaming Stutter retests:

1. **Baseline SDR Sanity Check (No Regression):**
   - Confirm Windows **Settings -> System -> Display -> HDR** is **OFF**.
   - Launch Desktop Mode (`nexa-agent.exe`), open the viewer in Chrome (`http://<LAN_IP>:3000` or active port), and confirm `1920x1080` desktop renders sharp colors at normal frame pacing (`~30–60 fps`, NOT `664 fps @ 76 Kbps` black frames).
2. **HDR Toggle Transition Check (Targets Defect 1 + Defect 4):**
   - Enable **Windows HDR (`Use HDR = ON`)** in Display Settings (requires HDR-capable display).
   - Verify Registry `AdvancedColorEnabled` (`MonitorDataStore\...\AdvancedColorEnabled`) changes `0 -> 1` while resolution stays `1920x1080`.
   - Confirm desktop stream does **not** collapse into a black `~76 Kbps` stream and highlights retain readable rolloff instead of clipped/grey blocks.
   - Toggle **Use HDR = OFF** while the session remains open and confirm colors snap back cleanly to SDR `B8G8R8A8_UNORM` without black frames.
3. **Evidence to Record:**
   - Chrome DevTools / `chrome://webrtc-internals` `bytesReceived` bitrate + `framesDecoded/s` during SDR, HDR-ON, and HDR-OFF transitions, plus screenshot confirmation on phone/viewer.
