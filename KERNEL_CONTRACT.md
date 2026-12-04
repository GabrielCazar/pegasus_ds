# Contrato de kernel requerido pelo Pegasus DS

## Estado e requisito de ABI

O inventário abaixo descreve o checkout versionado do Pegasus DS em
`51d72ef`. Nesse checkout, `pegasus-sys` expõe tipos de fronteira e retorna
indisponibilidade. O valor **1.0** em `REQUIRED_CARLIO_ABI` é provisório e
a negociação com o kernel permanece pendente.

## Contrato consultado e prova de desenvolvimento

No checkout CarlIO OS `abab0a7e0fc894a83cb3600e376b68f6b337f7e4`,
o [contrato da ABI](../carlio-os/docs/KERNEL_ABI.md) e o
[protocolo do dircache](../carlio-os/docs/DIRCACHE_PROTOCOL.md) documentam
as interfaces de referência. A prova executou um ELF estático de
`pegasusd --dircache` em CPL3 com UID 1000 e tabela
`/etc/pegasusds/identities.tsv`. O daemon respondeu pelo socket
`AF_UNIX SOCK_SEQPACKET`. O teste verificou recusa de tabela alternativa
e de registro do endpoint por cliente sem autorização, além da liberação
do endpoint na parada. O relatório registra BIOS e UEFI no QEMU local e
no NAS. [Evidência do perfil de serviço](../carlio-os/reports/validacao-dircache.md#validação-do-pegasusd-no-perfil-de-serviço)

O ELF foi compilado de uma árvore de desenvolvimento do Pegasus DS baseada
em `51d72ef`. A homologação exige fixar a revisão do daemon e da imagem
do kernel, reproduzir os testes e documentar as chamadas efetivamente usadas.

## Inventário

| Interface | Uso pretendido | Estado em `51d72ef` |
|---|---|---|
| `openat`, `read`, `write`, `close`, `fsync`, `renameat2`, `statx` | arquivos e commit durável do backend | não invocados |
| `mmap`, `munmap`, `mprotect` | nenhuma necessidade inicial; só após justificativa | não invocados |
| `clone`, `futex`, `execve`, sinais | runtime/processos | não invocados diretamente pelo código Pegasus |
| `getrandom`, `clock_gettime` | nonce, tokens e relógio | não invocados |
| `socket`, `bind`, `listen`, `accept4` | LDAP/LDAPS e sockets locais | não invocados |
| `AF_UNIX`, `SCM_RIGHTS`, `AF_INET`, `AF_INET6` | IPC e rede | não invocados |
| `SO_REUSEPORT`, `TCP_NODELAY`, `epoll_*`/`io_uring` | operação de rede | não invocados |
| `sendfile`, `splice` | transferência eficiente | não invocados |
| capacidade `CAP_NET_BIND_SERVICE`, drop UID/GID | portas 389/636 sem root | não implementado |
| sandbox seccomp-equivalente | whitelist no início do processo | não implementado |
| canal de dircache | cache de identidade opcional | caminho e protocolo pendentes; backend falha fechado |

Rust `std` pode usar interfaces do host internamente; o binário atual não chama
essas operações. A compatibilidade de `std` com o target CarlIO ainda precisa
ser provada no toolchain e runtime do kernel.

## Condições para habilitar implementação

Antes de implementar chamadas, registrar no ADR associado: repositório e revisão
CarlIO fixados; números, assinaturas, layouts e convenção de erros; negociação
de versão; permissões e identidade do chamador; tamanhos e ownership de buffers;
semântica de sinais, rede e sandbox; testes em QEMU; revisão de segurança. O
canal dircache precisa de schema tipado, limites, request-id e autorização por
operação. Um endpoint hipotético como `/dev/carlio/dircache` não é contrato.

## Prova do daemon SQLite em CPL3

O perfil `CARLIO_TEST_PEGASUS_ROOT` fixa o daemon em
`594f0ae1a226b6a7ac8c3e891ba71052a9cfd5b6`. O relatório registra a revisão
base do kernel e os hashes dos artefatos observados. No perfil Linux
atual, `bootstrap` exige SELinux enforcing e uma montagem LUKS2
validada. `serve` também requer `AF_UNIX/SOCK_STREAM`, `SO_PEERCRED`
e timeouts. O SQLite usa banco e journal persistentes com
`journal_mode=DELETE` e `synchronous=EXTRA`. O backend atual exige SQLite
3.54.0 ou superior. O fixture da revisão histórica exige nova homologação
com o binário e a biblioteca atualizados.

[Recusa de bootstrap em CPL3 e evidências de ABI](../carlio-os/reports/fase-5-pegasusds.md#bootstrap-do-daemon-atual-em-cpl3)
