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
NAS/KVM; consulte [o relatório CPL3 do CarlIO](../../carlio-os/reports/fase-5-pegasusds.md#socket-unix-nomeado-e-so_peercred-em-cpl3) e os logs listados ali. A prova direta de `accept4` nomeado verificou timeout com `EAGAIN`, interrupção por `SIGALRM` com `EINTR` e conexão posterior no mesmo listener.
Isso não fecha a integração do daemon: ainda não existe adapter/runtime CarlIO
usado pelo `pegasusd`, nem workload CPL3 do daemon atual. Também faltam os testes
do daemon com UID permitido/negado, timeouts, fechamento limpo e persistência
protegida. O teste positivo continua bloqueado até existir backend LUKS2 com
SELinux enforcing ou backend equivalente formalmente aprovado. Portanto não
declarar Pegasus DS operacional no CarlIO com base apenas na fixture do kernel.

## Reteste CPL3 da revisão fixada

O daemon do commit `01a0caa92a24e174b810503bd2109c4764cb8263` executou
pela ABI Linux de CarlIO `7edea7dcb7cb4093bc9cc0f634caa8002c35db11`
em BIOS e UEFI no QEMU local e no NAS cabeado. Todos os boots registraram
a recusa de bootstrap por falta de volume protegido e saída com status 1.
O transporte nativo e a reabertura do diretório após reboot continuam
pendentes. [Logs locais, NAS e hashes](../../release/carlio-7edea7d/README.md#pegasus).

## Opções de socket nativas na biblioteca CarlIO

A `libcarlio` passou a negociar ABI v1 e chamar diretamente as syscalls
de credenciais e timeouts de socket. A prova CPL3 valida a biblioteca
com socketpair. O consumo por `pegasus-sys`, o listener do daemon e o
volume protegido seguem como gates da integração.
[Transporte e provas CPL3](../../carlio-os/reports/fase-5-pegasusds.md#opções-de-socket-por-syscall-na-libcarlio).

## Espera por conexão no daemon Linux

O listener não bloqueante do daemon estaciona em `poll` até a fila ficar
pronta, repete a espera em caso de `EINTR` ou `EAGAIN` e atende a conexão
em um stream bloqueante com timeout. Falha ao configurar os timeouts
encerra aquela conexão. A regressão confirmou a fila vazia e a aceitação de
um cliente concorrente em host Linux.
[30 testes](logs/ipc-poll-host.log) · [Clippy](logs/ipc-poll-clippy.log).

O ELF Linux GNU recompilado a partir de `01a0caa` com a alteração acima
executou em CPL3 e recusou o bootstrap sem volume protegido, com status 1,
em BIOS e UEFI no QEMU local e em KVM no NAS cabeado. A recusa ocorre antes
da abertura do socket. O teste do listener em CPL3 requer um volume
admitido pela política do daemon.
[Hashes da ISO de diagnóstico e do ELF](../../carlio-os/reports/logs/pegasus-poll-cpl3.sha256) ·
[BIOS local](../../carlio-os/reports/logs/pegasus-poll-local-bios.log) ·
[UEFI local](../../carlio-os/reports/logs/pegasus-poll-local-uefi.log) ·
[BIOS NAS](../../carlio-os/reports/logs/pegasus-poll-nas-bios.log) ·
[UEFI NAS](../../carlio-os/reports/logs/pegasus-poll-nas-uefi.log) ·
[Hash no NAS antes e depois](../../carlio-os/reports/logs/pegasus-poll-nas.log).
