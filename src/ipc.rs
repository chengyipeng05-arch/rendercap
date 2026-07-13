//! Inter-process communication for rendercap captured text.
//!
//! ## Design
//!
//! The hook DLL (running inside the target process) writes captured text
//! data into a **shared memory ring buffer**. A consumer process reads
//! from the same shared memory to receive live text capture data.
//!
//! ## Why shared memory over named pipes?
//!
//! - **Zero-copy**: No kernel transitions for data payloads
//! - **Lock-free**: Single-producer, single-consumer ring buffer with
//!   atomic head/tail pointers — no blocking
//! - **Crash-safe**: Consumer can detect producer death by PID + timestamp
//!
//! ## Layout
//!
//! ```text
//! ┌─────────────────────────────┐
//! │ Control Header (64 bytes)   │ ← magic, version, pid, seq num, read/write offsets
//! ├─────────────────────────────┤
//! │ Ring Buffer Entries         │ ← circular: [entry_0, entry_1, ...]
//! │ (up to 64 KB total)         │
//! │ Each entry:                 │
//! │   [size: u32][type: u8][data: ...]
//! └─────────────────────────────┘
//! ```

use crate::types::{CapturedText, CaptureBatch};
use crate::Result;
use log::{info, warn, error};
use std::sync::atomic::{AtomicU64, Ordering};
use windows::Win32::System::Memory::*;
use windows::Win32::Foundation::*;

/// Name of the shared memory mapping, visible system-wide.
/// Scoped by process ID to allow multiple target processes.
const SHM_NAME_PREFIX: &str = "rendercap_capture_";

/// Maximum size of the shared memory region (64 KB)
const SHM_SIZE: usize = 64 * 1024;

/// Magic value for the control header
const SHM_MAGIC: u32 = 0x52434150; // "RCAP"

#[repr(C, packed)]
struct ShmControlHeader {
    magic: u32,           // SHM_MAGIC for validation
    version: u32,         // protocol version
    producer_pid: u32,    // PID of the hooked process
    frame_counter: u64,   // total frames captured
    write_offset: u64,    // next write position (advance by AtomicU64)
    read_offset: u64,     // last read position (set by consumer)
    _reserved: [u64; 4],  // future use
}

/// Initialize shared memory for the current process.
///
/// Called once during hook installation.
pub fn init_shared_memory() -> Result<()> {
    info!("IPC shared memory init (stub)");
    // TODO:
    // 1. CreateFileMappingW with INVALID_HANDLE_VALUE → page file backed
    // 2. MapViewOfFile to get a pointer
    // 3. Zero-init the control header
    // 4. Store the mapped pointer in a global
    Ok(())
}

/// Push a captured text entry into the ring buffer.
///
/// Called from the hook proxy functions on every intercepted DrawText call.
/// Lock-free: only writes to the write_offset via atomic CAS.
pub fn push_capture(capture: &CapturedText) {
    trace!("IPC push (stub): {:?}", capture.text);
    // TODO: Serialize to JSON bytes, write at write_offset,
    //       advance write_offset atomically
}

/// Read all pending captures from the ring buffer.
///
/// Called by the consumer process.
pub fn read_captures(process_id: u32) -> Vec<CapturedText> {
    trace!("IPC read (stub) for pid {}", process_id);
    Vec::new()
}

/// Clean up shared memory mapping.
pub fn cleanup() {
    info!("IPC cleanup (stub)");
}
