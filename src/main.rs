#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

/// Runs the app directly on the machine's native backend (`cargo run`).
#[cfg(all(feature = "desktop", target_os = "linux"))]
fn main() -> impl std::process::Termination {
    use nsh_platform_linux::{AppOptions, AppSource, Root};

    nsh_platform_linux::run_app(
        AppSource::Rust(Root::of::<chronicle::App>()),
        AppOptions {
            app_id: "app.chronicle".to_owned(),
            title: "Chronicle".to_owned(),
            size: (1100, 760),
            ..Default::default()
        },
    )
}

/// Without the `desktop` feature the binary has no window backend.
#[cfg(not(all(feature = "desktop", target_os = "linux")))]
fn main() {
    eprintln!(
        "Chronicle is a Native Shell (nsh) app: run `nsh run`, or build with `--features desktop` on Linux."
    );
}
