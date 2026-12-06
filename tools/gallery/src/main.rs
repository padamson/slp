//! The theoria CLI, run as `cargo theoria`.

fn main() -> std::process::ExitCode {
    theoria_cli::run(std::env::args_os())
}
