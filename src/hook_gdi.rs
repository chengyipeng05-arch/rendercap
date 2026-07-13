//! GDI text rendering API hooks.
//!
//! Intercepts GDI TextOutW and ExtTextOutW to capture text content
//! from legacy Win32 applications that don't use Direct2D.
//!
//! ## Coverage
//!
//! - `TextOutW` / `TextOutA` — basic text output
//! - `ExtTextOutW` / `ExtTextOutA` — extended text output with bounding rect
//!
//! These are the primary text output functions for classic Win32 controls,
//! MFC applications, older .NET WinForms, and many dialog procedures.

use crate::types::CapturedText;
use crate::ipc;
use crate::Result;
use log::{trace, warn};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct GdiHook {
    original_text_out_w: Option<*mut std::ffi::c_void>,
    original_ext_text_out_w: Option<*mut std::ffi::c_void>,
    installed: bool,
    frame_counter: u64,
}

impl GdiHook {
    pub fn new() -> Self {
        Self {
            original_text_out_w: None,
            original_ext_text_out_w: None,
            installed: false,
            frame_counter: 0,
        }
    }
}

impl GdiHook {
    /// Install the GDI text hooks using MinHook.
    pub fn install() -> Result<()> {
        log::info!("GDI hook installation: pending implementation");
        Ok(())
    }

    /// Remove the GDI text hooks.
    pub fn remove() -> Result<()> {
        log::info!("GDI hook removal: pending implementation");
        Ok(())
    }
}

// --- Proxy functions ---

/// Proxy for TextOutW.
///
/// BOOL TextOutW(
///   HDC    hdc,
///   int    x,
///   int    y,
///   LPCWSTR lpString,
///   int    cchString
/// );
unsafe extern "system" fn proxy_text_out_w(
    _hdc: HDC,
    _x: i32,
    _y: i32,
    _lp_string: *const u16,
    _cch_string: i32,
) -> i32 {
    trace!("TextOutW intercepted (proxy stub)");
    // TODO: Extract text string from lp_string (cch_string characters)
    // TODO: Get font info from HDC (GetCurrentObject(OBJ_FONT) → GetTextFace/GetTextMetrics)
    // TODO: Compute bounding rectangle (x, y + text extent)
    // TODO: Get HWND from HDC (WindowFromDC)
    // TODO: Push to IPC
    // TODO: Call original TextOutW
    1 // TRUE placeholder
}

/// Proxy for ExtTextOutW.
///
/// BOOL ExtTextOutW(
///   HDC       hdc,
///   int       x,
///   int       y,
///   UINT      options,
///   const RECT *lprc,
///   LPCWSTR   lpString,
///   UINT      cchString,
///   const INT  *lpDx
/// );
///
/// This is preferred over TextOutW because it provides the bounding
/// rectangle directly (lprc parameter).
unsafe extern "system" fn proxy_ext_text_out_w(
    _hdc: HDC,
    _x: i32,
    _y: i32,
    _options: u32,
    _lprc: *const std::ffi::c_void, // RECT*
    _lp_string: *const u16,
    _cch_string: u32,
    _lp_dx: *const i32,
) -> i32 {
    trace!("ExtTextOutW intercepted (proxy stub)");
    // TODO: Extract text, bounding rect from lprc, font info
    // TODO: Push to IPC
    // TODO: Call original ExtTextOutW
    1 // TRUE placeholder
}
