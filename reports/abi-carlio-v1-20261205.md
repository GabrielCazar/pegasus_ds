# Fechamento da superfície ABI CarlIO v1 — 2026-12-05

## Revisões de referência

- CarlIO OS: `3f467c4` (ABI kernel declarada 1.0.0).
- Pegasus DS: `8399a0b` como revisão base; as alterações deste relatório ainda
  estão no checkout de trabalho.

## Feito nesta rodada

- Atualizado `KERNEL_CONTRACT.md` para refletir as revisões e separar a prova
  histórica `SOCK_SEQPACKET` do gate atual `SOCK_STREAM`.
- Especificada a negociação major/minor, o endpoint Unix, o layout de
  `SO_PEERCRED` (PID/UID/GID), timeouts e os gates de integração.
- Acrescentados ao `pegasus-sys` a validação de versão e os tipos/operações
  tipados para credenciais e timeouts. Os backends continuam fail-closed.
- Acrescentados a `libcarlio` os tipos e métodos de fronteira correspondentes.
- Corrigida a matriz ABI do CarlIO para declarar AF_UNIX/SO_PEERCRED e os
  limites atuais de accept, persistência VFS e validação CPL3.

## Verificação local

- `cargo test --offline --locked --workspace --all-targets` no Pegasus DS:
  27 testes passaram.
- `cargo clippy --offline --locked -p pegasus-sys -- -D warnings`: passou.
- `cargo check --offline --locked -p libcarlio`: passou.
- `rustfmt --check` nos arquivos editados da biblioteca passou.
- `cargo fmt --all -- --check` no CarlIO encontra diffs preexistentes em
  arquivos fora desta alteração; nenhum formato amplo foi aplicado.

## Gate que permanece aberto

Isto fecha a especificação e a superfície tipada, não o transporte do daemon.
`pegasusd` continua usando `std`/`rustix` em Linux; não existe adapter syscall
CarlIO compilável no target nem workload CPL3 do daemon atual. Permanecem
necessários o backend de runtime CarlIO, ligação ao socket/VFS, espera de
accept acordável e testes CPL3 BIOS/UEFI no host e NAS com credenciais distintas,
recusa de UID, timeouts e fechamento limpo. Portanto não declarar Pegasus DS
operacional no CarlIO com base nesta rodada.
