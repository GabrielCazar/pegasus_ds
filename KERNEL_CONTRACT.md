# Contrato de kernel requerido pelo Pegasus DS

## Estado e requisito de ABI

Este documento é um inventário de requisitos, não uma declaração de suporte.
O repositório consultável indicado pelo projeto não forneceu uma especificação
verificável de ABI ou de interface de cache durante esta mudança. Não foram
inventados números de syscall nem caminhos de dispositivo. `pegasus-sys`
atualmente expõe apenas os tipos de fronteira e declara todos os recursos como
indisponíveis. O mínimo de ABI desejado é **1.0** (`REQUIRED_CARLIO_ABI`), mas
essa versão é provisória e não foi negociada com o CarlIO OS.

## Inventário

| Interface | Uso pretendido | Estado neste commit |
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
