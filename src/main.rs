fn main() {
    println!("rendercap CLI — coming soon!");
    println!();
    println!("rendercap intercepts Windows text rendering APIs");
    println!("to extract structured text + position data before GPU rasterization.");
    println!();
    println!("Usage:");
    println!("  rendercap inject <pid>    -- inject hook DLL into running process");
    println!("  rendercap watch <pid>     -- live-stream captured text");
    println!("  rendercap snapshot <pid>  -- one-shot dump");
}
