//! rendercap CLI — inject hooks into a target process and consume captured text.
//!
//! Usage:
//!     rendercap inject <pid>
//!     rendercap inject --name <process_name>
//!     rendercap watch <pid>        # live stream of captured text
//!     rendercap snapshot <pid>     # one-shot dump of current frame

use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "rendercap", version, about = "Intercept Windows text rendering before GPU rasterization")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inject the rendercap hook DLL into a running process
    Inject {
        /// Target process ID
        pid: u32,
        /// Path to the target executable (alternative to PID)
        #[arg(long)]
        name: Option<String>,
    },
    /// Watch live captured text from a hooked process
    Watch {
        /// Process ID to watch
        pid: u32,
        #[arg(long, default_value = "100")]
        poll_ms: u64,
    },
    /// One-shot: read current frame captures and exit
    Snapshot {
        /// Process ID to snapshot
        pid: u32,
        /// Output as JSON lines
        #[arg(long)]
        json: bool,
    },
}

fn main() -> Result<()> {
    env_logger::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Inject { pid, name } => {
            println!("Injection into pid {} (stub)", pid);
            // TODO:
            // 1. Open target process
            // 2. Allocate memory in target process
            // 3. Write hook DLL path
            // 4. Create remote thread: LoadLibraryW(hook_dll_path)
            // 5. Wait for initialization confirmation via shared memory
            Ok(())
        }
        Commands::Watch { pid, poll_ms } => {
            println!("Watching pid {} every {}ms (stub)", pid, poll_ms);
            // TODO:
            // 1. Open shared memory for pid
            // 2. Poll at poll_ms interval
            // 3. Print new captures
            Ok(())
        }
        Commands::Snapshot { pid, json } => {
            println!("Snapshot pid {} (stub, json={})", pid, json);
            // TODO:
            // 1. Open shared memory for pid
            // 2. Read all pending captures
            // 3. If json, print JSON array; else pretty-print
            Ok(())
        }
    }
}
