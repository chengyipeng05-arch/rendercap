//! rendercap — Intercept Windows DrawText/DrawTextLayout before GPU rendering.
//!
//! This library provides the core hook infrastructure:
//! - Direct2D DrawText/DrawTextLayout hook (modern Windows apps)
//! - GDI TextOut/ExtTextOut hook (legacy Win32 apps)
//! - Shared memory IPC for communicating captured text to consumer processes

#![cfg(windows)]

pub mod types;
pub mod hook_d2d;
pub mod hook_gdi;
pub mod ipc;

use log::{info, warn, error};
use thiserror::Error;

/// Result type for rendercap operations
pub type Result<T> = std::result::Result<T, RcError>;

/// Errors that can occur during hook operations
#[derive(Error, Debug)]
pub enum RcError {
    #[error("Hook initialization failed: {0}")]
    HookInit(String),
    #[error("IPC initialization failed: {0}")]
    IpcInit(String),
    #[error("Process injection failed: {0}")]
    Injection(String),
    #[error("Windows API error: {0}")]
    Win32(#[from] windows::core::Error),
    #[error("MinHook error: {0}")]
    MinHook(String),
}

/// Initialize the rendercap hook system in the current process.
///
/// Installs hooks on Direct2D and GDI text rendering functions.
/// Captured text data is written to the shared memory ring buffer
/// and can be consumed by callers reading from [`ipc::CaptureReader`].
pub fn init() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("rendercap initializing...");

    // Initialize MinHook
    unsafe {
        if minhook::MH_Initialize() != minhook::MH_STATUS::MH_OK {
            return Err(RcError::MinHook("MH_Initialize failed".into()));
        }
    }
    info!("MinHook initialized");

    // Initialize IPC
    ipc::init_shared_memory()?;
    info!("IPC shared memory initialized");

    // Install hooks
    hook_d2d::install()?;
    hook_gdi::install()?;

    info!("rendercap hooks installed successfully");
    Ok(())
}

/// Shut down hooks and clean up resources.
pub fn shutdown() {
    info!("rendercap shutting down...");
    unsafe {
        let _ = hook_gdi::remove();
        let _ = hook_d2d::remove();
        minhook::MH_Uninitialize();
    }
    ipc::cleanup();
    info!("rendercap shutdown complete");
}
