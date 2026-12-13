# pegasus-sys

Fronteira tipada para operações do kernel consumidas pelos serviços Pegasus.
No Linux, `LinuxAbi` implementa `SO_PEERCRED` e `SO_RCVTIMEO`/`SO_SNDTIMEO`
com `rustix`, sem código `unsafe` nesta crate. `pegasusd` usa esses métodos
para autenticar cada conexão e limitar E/S assim que aceita o cliente.

`CarlioAbi` permanece fail-closed. A ABI do kernel CarlIO possui as operações
correspondentes, mas ainda falta um transporte syscall do processo Pegasus, um
target Rust/runtime que compile o daemon e validação CPL3 BIOS/UEFI. Portanto
não declare suporte do Pegasus DS no CarlIO com base na implementação Linux.

Verificação: `cargo test --offline --locked --workspace --all-targets` e
`cargo clippy --offline --locked --workspace --all-targets -- -D warnings`.
