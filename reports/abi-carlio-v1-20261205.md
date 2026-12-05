# Fechamento da superfície ABI CarlIO v1 — 2026-12-05

## Revisões de referência

- CarlIO OS: `d6572193394b1fccb1bc0f33fa8cfdf17f6916de` (ABI kernel 1.0.0);
  implementação de socket da fixture em `4b2d41e1c2859693e5d14fa27f786ed45c13eb2d`.
- Pegasus DS: `61c1da2b297f4228f320ed9b9c00acffc28c7371` (inclui `LinuxAbi`;
  o adaptador CarlIO continua fail-closed).

## Feito nesta rodada

- Atualizado `KERNEL_CONTRACT.md` para refletir as revisões e separar a prova
  histórica `SOCK_SEQPACKET` do gate atual `SOCK_STREAM`.
- Especificada a negociação major/minor, o endpoint Unix, o layout de
  `SO_PEERCRED` (PID/UID/GID), timeouts e os gates de integração.
- Implementado `LinuxAbi` em `pegasus-sys` para ler `SO_PEERCRED` e configurar
  timeouts de envio/recepção via `rustix`; `pegasusd` agora usa essa fronteira
  por conexão. `CarlioAbi` continua fail-closed.
- Acrescentados a `libcarlio` os tipos e métodos de fronteira correspondentes.
- Corrigida a matriz ABI do CarlIO para declarar AF_UNIX/SO_PEERCRED e os
  limites atuais de accept, persistência VFS e validação CPL3.

## Verificação local

- `cargo test --offline --locked --workspace --all-targets`: 29 testes
  passaram, incluindo provas Linux de credenciais e timeouts
  ([log](logs/abi-carlio-host-20261205.log)).
- `cargo clippy --offline --locked --workspace --all-targets -- -D warnings`:
  passou ([log](logs/abi-carlio-clippy-20261205.log)).
- `cargo check --offline --locked -p pegasusd --target x86_64-unknown-none`:
  bloqueado porque a toolchain não tem `std` para esse target
  ([log](logs/abi-carlio-target-20261205.log)); só `x86_64-unknown-linux-gnu`
  está instalado no checkout DS.
- `cargo check --offline --locked -p libcarlio`: passou.
- `rustfmt --check` nos arquivos editados da biblioteca passou.
- `cargo fmt --all -- --check` no CarlIO encontra diffs preexistentes em
  arquivos fora desta alteração; nenhum formato amplo foi aplicado.

## Gate que permanece aberto

O backend Linux do daemon usa a superfície `pegasus-sys` para credenciais e
timeouts. A fixture do CarlIO comprova o transporte do socket Unix nomeado, o
accept bloqueante acordável e `SO_PEERCRED` bilateral em BIOS/UEFI local e
NAS/KVM; consulte [o relatório CPL3 do CarlIO](../../carlio-os/reports/fase-5-pegasusds.md#socket-unix-nomeado-e-so_peercred-em-cpl3) e os logs listados ali. O timeout finito do accept nomeado passou; a interrupção por sinal ainda não tem teste direto.
Isso não fecha a integração do daemon: ainda não existe adapter/runtime CarlIO
usado pelo `pegasusd`, nem workload CPL3 do daemon atual. Também faltam os testes
do daemon com UID permitido/negado, timeouts, fechamento limpo e persistência
protegida. O teste positivo continua bloqueado até existir backend LUKS2 com
SELinux enforcing ou backend equivalente formalmente aprovado. Portanto não
declarar Pegasus DS operacional no CarlIO com base apenas na fixture do kernel.
