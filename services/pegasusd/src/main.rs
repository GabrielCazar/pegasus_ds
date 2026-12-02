#![forbid(unsafe_code)]

#[cfg(target_os = "linux")]
mod linux;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    match linux::run() {
        Ok(()) => return std::process::ExitCode::SUCCESS,
        Err(reason) => eprintln!("pegasusd: {reason}"),
    }

    #[cfg(not(target_os = "linux"))]
    eprintln!("pegasusd: este perfil requer Linux");

    std::process::ExitCode::FAILURE
}
