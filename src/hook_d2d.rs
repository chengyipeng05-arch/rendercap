//! Direct2D rendering API hooks.
//!
//! Intercepts ID2D1RenderContext::DrawText and DrawTextLayout
//! to extract text content before GPU rasterization.
//!
//! ## How it works
//!
//! We use MinHook to detour the Direct2D device-level render context methods.
//! At the interception point:
//! 1. Read the IDWriteTextFormat/IDWriteTextLayout to extract text + format info
//! 2. Record the bounding rectangle and HWND context
//! 3. Forward the call to the original DrawText/DrawTextLayout
//! 4. Push the captured data into the shared memory ring buffer

use crate::types::CapturedText;
use crate::ipc;
use crate::Result;
use log::{trace, warn};

/// A vtable-based hook for ID2D1RenderContext vtable methods.
///
/// Direct2D render contexts use COM vtables where each method has
/// a fixed index. We hook the function pointers at the vtable level
/// rather than by function name.
pub struct D2DHook {
    /// Original DrawText function pointer (vtable slot)
    original_draw_text: Option<*mut std::ffi::c_void>,
    /// Original DrawTextLayout function pointer (vtable slot)
    original_draw_text_layout: Option<*mut std::ffi::c_void>,
    /// Whether hooks are currently installed
    installed: bool,
}

impl D2DHook {
    pub fn new() -> Self {
        Self {
            original_draw_text: None,
            original_draw_text_layout: None,
            installed: false,
        }
    }
}

impl D2DHook {
    /// Install the Direct2D hooks.
    ///
    /// This scans loaded modules for d2d1.dll, locates the vtable entries
    /// for the render context, and installs MinHook detours.
    pub fn install() -> Result<()> {
        // TODO: Implementation
        // 1. Get a ID2D1DeviceContext instance (or create one)
        // 2. Read its vtable
        // 3. Locate DrawText (vtable index ~50) and DrawTextLayout (~51)
        // 4. Install MinHook detours pointing to our proxy functions
        // 5. Store original function pointers for forwarding
        log::info!("Direct2D hook installation: pending implementation");
        Ok(())
    }

    /// Remove the Direct2D hooks.
    pub fn remove() -> Result<()> {
        log::info!("Direct2D hook removal: pending implementation");
        Ok(())
    }
}

// --- Proxy functions (the actual detours) ---

/// Proxy for ID2D1RenderContext::DrawText.
///
/// Extracts:
/// - The string being drawn (from IDWriteTextFormat or directly)
/// - The layout rectangle
/// - Font name and size
/// - HWND (from the render target's associated window)
unsafe extern "system" fn proxy_draw_text(
    // In a real implementation, this would match the COM calling convention
    // for ID2D1RenderContext::DrawText:
    //
    // HRESULT DrawText(
    //     ID2D1RenderContext* this,
    //     const WCHAR* string,
    //     UINT32 stringLength,
    //     IDWriteTextFormat* textFormat,
    //     const D2D1_RECT_F* layoutRect,
    //     ID2D1Brush* defaultFillBrush,
    //     D2D1_DRAW_TEXT_OPTIONS options,
    //     D2D1_DRAW_TEXT_ANNOTATION_PROGRESS* annotationProgress
    // );
    _string: *const u16,
    _string_length: u32,
    _text_format: *const std::ffi::c_void,
    _layout_rect: *const std::ffi::c_void,
    // ... additional params
) -> i32 {
    trace!("DrawText intercepted (proxy stub)");
    // TODO: Extract text, position, font info
    // TODO: Push to IPC
    // TODO: Call original
    0 // S_OK placeholder
}

// --- DrawTextLayout interception ---

/// Proxy for ID2D1RenderContext::DrawTextLayout.
///
/// DrawTextLayout carries richer formatting information (runs of different
/// formatting within the same layout, precise glyph positions).
unsafe extern "system" fn proxy_draw_text_layout(
    _origin: *const std::ffi::c_void,
    _text_layout: *const std::ffi::c_void,
    _default_fill_brush: *const std::ffi::c_void,
    _options: u32,
) -> i32 {
    trace!("DrawTextLayout intercepted (proxy stub)");
    // TODO: Walk IDWriteTextLayout.GetText() / GetLineMetrics etc.
    // TODO: Extract per-line text, positions, font info
    // TODO: Push to IPC
    // TODO: Call original
    0 // S_OK placeholder
}
