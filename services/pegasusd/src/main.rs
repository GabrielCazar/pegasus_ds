#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    match pegasusd::run(&pegasus_sys::LinuxAbi) {
        Ok(()) => return std::process::ExitCode::SUCCESS,
        Err(reason) => eprintln!("pegasusd: {reason}"),
    }

    #[cfg(not(target_os = "linux"))]
    eprintln!("pegasusd: este perfil requer Linux");

    std::process::ExitCode::FAILURE
}
