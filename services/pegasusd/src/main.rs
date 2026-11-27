#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(feature = "directory-diagnostic")]
mod diagnostic;

#[cfg(all(feature = "directory-diagnostic", unix))]
mod checkpoint;

#[cfg(all(feature = "dircache", target_os = "linux"))]
mod dircache;

fn main() -> ExitCode {
    #[cfg(all(feature = "dircache", target_os = "linux"))]
    if let [flag, path] = std::env::args_os().skip(1).collect::<Vec<_>>().as_slice() {
        if flag == "--dircache" {
            return match dircache::run(path.as_ref()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Pegasus DS: falha na integração dircache: {error}");
                    ExitCode::FAILURE
                }
            };
        }
    }

    #[cfg(all(feature = "directory-diagnostic", unix))]
    {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        if let [flag, path] = args.as_slice() {
            let result = match flag.to_str() {
                Some("--checkpoint-diagnostic") => checkpoint::exercise(path.as_ref()),
                Some("--verify-checkpoint") => checkpoint::load(path.as_ref()).map(|_| ()),
                _ => return unavailable(),
            };
            return match result {
                Ok(()) => {
                    println!("Pegasus DS: checkpoint recuperado.");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("Pegasus DS: falha no checkpoint: {error}");
                    ExitCode::FAILURE
                }
            };
        }
    }

    #[cfg(feature = "directory-diagnostic")]
    if std::env::args_os().nth(1).is_none() {
        return match diagnostic::run() {
            Ok(()) => {
                println!("Pegasus DS: operações locais de diretório verificadas.");
                ExitCode::SUCCESS
            }
            Err(step) => {
                eprintln!("Pegasus DS: diagnóstico falhou na etapa {step}.");
                ExitCode::FAILURE
            }
        };
    }

    unavailable()
}

fn unavailable() -> ExitCode {
    eprintln!("Pegasus DS: serviço de rede indisponível, requer autenticação e armazenamento.");
    ExitCode::FAILURE
}
