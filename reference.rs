//! Rustium reference browser. Run with an optional URL or --private.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![deny(unsafe_code)]
mod brand;
mod desktop;
#[allow(unsafe_code)]
mod profile;

fn run() -> rustium::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (start, private) = match args.as_slice() {
        [] => (brand::START, false),
        [arg] if arg == "--private" => (brand::START, true),
        [arg] if !arg.starts_with('-') => (arg.as_str(), false),
        _ => return Err("Usage: rustium [ADDRESS | --private]".into()),
    };
    desktop::launch(rustium::nav::address(start)?, private)
}
fn main() -> rustium::Result<()> {
    std::thread::Builder::new()
        .name("rustium".into())
        .stack_size(24 << 20)
        .spawn(run)
        .map_err(|e| e.to_string())?
        .join()
        .map_err(|_| "Browser thread failed")?
}
