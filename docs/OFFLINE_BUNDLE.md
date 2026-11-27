# Pacote offline do Pegasus DS

No NAS Manjaro, o pacote está em
`/home/gabriel/pegasus-ds/offline/2026-11-24`. As cópias extraídas dos
projetos ficam nas pastas `Pegasus DS` e `CarlIO OS` em `Área de trabalho`.

## Base CarlIO OS

A revisão de referência é `2400eb06183396f44ccb276668908d1f84e9c90c` do
[CarlIO OS](https://github.com/GabrielCazar/carlio-os). O painel usa como
referência `progress/index.html`, com resumo por tarefa, fases expansíveis e
cartões de estado. Para implementação, leia `docs/KERNEL_ABI.md` e
`reports/fase-5-pegasusds.md` no pacote CarlIO OS.

A ABI v1.0.0 descreve `libcarlio` e o contrato tipado `KernelAbi`. O relatório
registra o transporte de syscalls, o enforcement de capacidades, a persistência
e a rede como pré-requisitos de integração. Na tabela da ABI, `socket`, `bind`
e `listen` aparecem com suporte parcial e `accept4`/`connect` como pendentes.
A integração em userspace depende de um workload de conformidade em VMs
CarlIO e de evidência de isolamento, persistência e rede para esse workload.

## Conteúdo do pacote

| Arquivo ou diretório | Conteúdo |
|---|---|
| `pegasus-ds.tar.gz` | Árvore do projeto com o trabalho local, o lockfile e o painel |
| `carlio-os.tar.gz` | Fontes versionadas da revisão CarlIO OS acima, exportadas por `git archive` |
| `rust-toolchain-x86_64-unknown-linux-gnu.tar.gz` | Toolchain local Rust 1.100.0, incluindo Cargo, Clippy e rustfmt |
| `references/` | RFCs 1035, 2782, 4120, 4511, 4513, 4752, 5905 e 8446, MS-SMB2 em HTML e PDF e páginas PAM dos ADRs |
| `manjaro/` | GCC e libisl do Manjaro com assinaturas verificadas a partir dos chaveiros distribuídos pelo sistema |
| `SHA256SUMS` | Verificação de integridade dos arquivos |

As RFCs vêm de `https://www.rfc-editor.org/rfc/rfc<N>.txt`. A especificação
MS-SMB2 vem de Microsoft Open Specifications. As páginas PAM vêm de man7.org
e da documentação do systemd.

O Cargo resolve oito crates locais com o lockfile atual. PostgreSQL, gestão de
chaves e componentes de interoperabilidade dependem de seleção e versionamento
nas fases correspondentes. O host de build Linux precisa de um linker e das
bibliotecas de sistema compatíveis com a toolchain arquivada.

## Uso

Execute a partir do diretório do pacote e extraia em um diretório de trabalho.

```sh
sha256sum -c SHA256SUMS
mkdir -p work/pegasus-ds work/carlio-os work/rust
tar -xzf pegasus-ds.tar.gz -C work/pegasus-ds
tar -xzf carlio-os.tar.gz -C work/carlio-os
tar -xzf rust-toolchain-x86_64-unknown-linux-gnu.tar.gz -C work/rust
export PATH="$PWD/work/rust/bin:$PATH"
cd work/pegasus-ds
cargo test --locked --offline --workspace --all-features
```

No NAS Manjaro, use o GCC arquivado quando o host não tiver `cc`. A partir do
diretório do pacote, depois de extrair os arquivos e antes de entrar em
`work/pegasus-ds`, configure a toolchain numa sessão de shell dedicada.

```sh
mkdir -p work/linker
for package in manjaro/*.pkg.tar.zst; do
  tar --exclude='./.PKGINFO' --exclude='./.BUILDINFO' --exclude='./.MTREE' \
    -xf "$package" -C work/linker
done
export PATH="$PWD/work/rust/bin:$PWD/work/linker/usr/bin:$PATH"
export LD_LIBRARY_PATH="$PWD/work/linker/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$PWD/work/linker/usr/bin/gcc"
cd work/pegasus-ds
cargo test --locked --offline --workspace --all-features
```

Abra `progress/html/index.html` diretamente no navegador. Depois de editar o
roadmap ou o workspace, regenere com `python3 scripts/update-progress.py`.
