#![forbid(unsafe_code)]

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let integrated = args.iter().any(|arg| arg == "--integrated");
    if !args.iter().any(|arg| arg == "--print-config") {
        eprintln!("uso: pegasusds-install --print-config [--integrated]");
        eprintln!("Este scaffold imprime configuração; não instala arquivos ou units.");
        std::process::exit(2);
    }
    let carlio = env::var("PEGASUSDS_TARGET_OS").is_ok_and(|value| value == "carlio")
        || std::fs::read_to_string("/etc/os-release")
            .is_ok_and(|contents| contents.to_ascii_lowercase().contains("carlio"));
    let enabled = integrated && carlio;
    if integrated && !carlio {
        eprintln!("warning: CarlIO não detectado; emitindo configuração standalone.");
    }
    println!("[integration]");
    println!("kernel_dir_cache = {enabled}");
    println!("nss_backend = {enabled}");
    println!("pam_hook = {enabled}");
    println!("audit_bridge = {enabled}");
}
