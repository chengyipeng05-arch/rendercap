//! Core data types for rendercap captured text elements.

use serde::{Deserialize, Serialize};

/// A single captured text element extracted from a rendering API call.
///
/// Every time an application calls DrawText, DrawTextLayout, TextOut, etc.,
/// rendercap intercepts the call and records one of these structs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedText {
    /// The actual Unicode text string being drawn
    pub text: String,
    /// Bounding rectangle: [left, top, right, bottom] in client coordinates
    pub position: [i32; 4],
    /// Font name (if available from the API call)
    pub font_name: String,
    /// Font size in DIPs or logical units (depending on API)
    pub font_size: f32,
    /// Render target format (0=Direct2D, 1=GDI)
    pub api_source: ApiSource,
    /// Window handle where the text is being drawn
    pub hwnd: u64,
    /// Process ID of the target application
    pub process_id: u32,
    /// Monotonically increasing frame/sequence number
    pub frame_id: u64,
    /// Timestamp (monotonic nanoseconds) at capture time
    pub timestamp_ns: u64,
}

impl CapturedText {
    /// Create a new CapturedText from Direct2D interception
    pub fn from_d2d(
        text: String,
        position: [i32; 4],
        font_name: String,
        font_size: f32,
        hwnd: u64,
        process_id: u32,
        frame_id: u64,
    ) -> Self {
        Self {
            text,
            position,
            font_name,
            font_size,
            api_source: ApiSource::Direct2D,
            hwnd,
            process_id,
            frame_id,
            timestamp_ns: timestamp_nanos(),
        }
    }

    /// Create a new CapturedText from GDI interception
    pub fn from_gdi(
        text: String,
        position: [i32; 4],
        font_name: String,
        font_size: f32,
        hwnd: u64,
        process_id: u32,
        frame_id: u64,
    ) -> Self {
        Self {
            text,
            position,
            font_name,
            font_size,
            api_source: ApiSource::Gdi,
            hwnd,
            process_id,
            frame_id,
            timestamp_ns: timestamp_nanos(),
        }
    }

    /// Returns the center x,y of the bounding rectangle
    pub fn center(&self) -> (i32, i32) {
        let x = (self.position[0] + self.position[2]) / 2;
        let y = (self.position[1] + self.position[3]) / 2;
        (x, y)
    }
}

/// Source rendering API
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApiSource {
    /// Intercepted from Direct2D (ID2D1RenderContext::DrawText/DrawTextLayout)
    Direct2D,
    /// Intercepted from GDI (TextOutW/ExtTextOutW)
    Gdi,
}

/// A batch of captures, the primary output format for consumers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureBatch {
    /// Process ID these captures came from
    pub process_id: u32,
    /// All captured text elements in this batch
    pub captures: Vec<CapturedText>,
    /// Total captures since hook was installed (for dedup)
    pub cumulative_count: u64,
}

fn timestamp_nanos() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}
