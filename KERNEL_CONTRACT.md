# Contrato de kernel requerido pelo Pegasus DS

## Estado e requisito de ABI

Revisões de referência desta integração: CarlIO OS
`d6572193394b1fccb1bc0f33fa8cfdf17f6916de` (ABI kernel 1.0.0) e Pegasus DS
`61c1da2b297f4228f320ed9b9c00acffc28c7371`. A implementação do socket Unix
foi introduzida em CarlIO `4b2d41e1c2859693e5d14fa27f786ed45c13eb2d`; o
probe de versão da ABI foi adicionado em `39238305c9f8da84004cbfdef6bec8347753bc8d`.
A ABI v1 define chamadas Linux x86-64 e a
extensão `carlio_abi_version` (`0x43410002`); v1.0 é a versão mínima requerida.
Revisões posteriores devem atualizar esta seção e repetir os gates CPL3.

O `pegasus-sys` fornece o contrato `KernelAbi` usado pelo daemon para
credenciais e timeouts iniciais de cada conexão. O executável Linux injeta
`LinuxAbi`. O [executável de integração do Patmos](../integration/pegasusd-carlio/)
injeta a implementação baseada em `libcarlio` e exige ABI v1 antes de
executar o daemon. Esse ELF usa o runtime Linux GNU sobre a ABI de
compatibilidade do CarlIO para SQLite, VFS e ciclo de vida dos sockets.
O perfil autônomo `CarlioAbi` do `pegasus-sys` permanece fail-closed.
A homologação requer volume protegido e execução do fluxo autenticado.

## Evidência histórica (não é gate da revisão atual)

No checkout CarlIO OS `3f467c4`,
o [contrato da ABI](../carlio-os/docs/KERNEL_ABI.md) e o
[protocolo do dircache](../carlio-os/docs/DIRCACHE_PROTOCOL.md) documentam
as interfaces então usadas. A prova histórica executou um ELF estático de
`pegasusd --dircache` em CPL3 com UID 1000 e tabela
`/etc/pegasusds/identities.tsv`. O daemon respondeu pelo socket
`AF_UNIX SOCK_SEQPACKET`. O teste verificou recusa de tabela alternativa
e de registro do endpoint por cliente sem autorização, além da liberação
do endpoint na parada. O relatório registra BIOS e UEFI no QEMU local e
no NAS. [Evidência do perfil de serviço](../carlio-os/reports/validacao-dircache.md#validação-do-pegasusd-no-perfil-de-serviço)

Esse resultado é evidência de uma revisão anterior, não comprova o daemon
SQLite nem a ABI v1 atual. A homologação da revisão `8399a0b` exige novo ELF,
imagem fixada, integração `SOCK_STREAM` e credenciais revisadas abaixo.

## Inventário

| Interface | Uso pretendido | Estado observado |
|---|---|---|
| `openat`, `read`, `write`, `close`, `fsync`, `renameat2`, `statx` | arquivos e commit durável do backend | daemon Linux usa `std`/SQLite; chamadas diretas via `pegasus-sys` indisponíveis |
| `mmap`, `munmap`, `mprotect` | nenhuma necessidade inicial; só após justificativa | não invocados |
| `clone`, `futex`, `execve`, sinais | runtime/processos | não invocados diretamente pelo código Pegasus |
| `getrandom`, `clock_gettime` | nonce, tokens e relógio | daemon Linux usa `rustix`/`std`; adaptador CarlIO indisponível |
| `socket`, `bind`, `listen`, `accept4`, `connect` | LDAP/LDAPS e IPC local | CarlIO: IPv4 TCP parcial; AF_UNIX stream nomeado implementado no VFS em memória; `accept4` bloqueante acordável comprovado pela fixture CPL3 em BIOS/UEFI local e NAS/KVM; daemon DS usa `pegasus-sys::LinuxAbi` sobre rustix para credenciais/timeouts |
| `AF_UNIX`, `SO_PEERCRED`, `SCM_RIGHTS`, `AF_INET`, `AF_INET6` | IPC e rede | CarlIO: AF_UNIX stream e `SO_PEERCRED` PID/UID/GID implementados; SCM_RIGHTS e IPv6 pendentes; DS ainda não tem adaptador/runtime CarlIO; backend Linux de credenciais/timeouts ativo |
| `SO_RCVTIMEO`, `SO_SNDTIMEO` | limitar E/S do IPC | CarlIO: timeouts por socket implementados; cobertura CPL3 integrada do daemon pendente |
| `SO_REUSEPORT`, `TCP_NODELAY`, `epoll_*`/`io_uring` | operação de rede | não invocados |
| `sendfile`, `splice` | transferência eficiente | não invocados |
| capacidade `CAP_NET_BIND_SERVICE`, drop UID/GID | portas 389/636 sem root | não implementado |
| sandbox seccomp-equivalente | whitelist no início do processo | não implementado |
| canal de dircache | cache de identidade opcional | caminho e protocolo pendentes; backend falha fechado |

Rust `std` pode usar interfaces do host internamente; o binário atual não chama
essas operações. A compatibilidade de `std` com o target CarlIO ainda precisa
ser provada no toolchain e runtime do kernel.

## Contrato mínimo Pegasus DS ↔ CarlIO

- Negociar major/minor por `carlio_abi_version` antes de habilitar o backend;
  rejeitar major incompatível e não inferir suporte a partir de `uid=0`.
- O endpoint é `AF_UNIX/SOCK_STREAM`, com caminho absoluto resolvido no VFS.
  `bind` e `connect` recebem `sockaddr_un` limitado a 108 bytes incluindo NUL;
  `listen` seguido de `accept4` cria um fd independente. No CarlIO atual, o
  accept bloqueante estaciona a tarefa e acorda com a prontidão da fila; a
  fixture CPL3 comprovou timeout de 100 ms e retorno `EINTR` após `SIGALRM`
  sem `SA_RESTART` em fila vazia. O daemon atual ainda não está
  homologado com o volume protegido. O runtime do daemon espera prontidão com `poll`
  e aceita conexões por um listener não bloqueante, repetindo a espera em
  caso de interrupção ou se a prontidão desaparecer antes do accept.
- `getsockopt(SOL_SOCKET, SO_PEERCRED)` devolve exatamente 12 bytes em ordem
  nativa x86-64: `pid: i32`, `uid: u32`, `gid: u32`. O kernel captura os dados
  na conexão, não os aceita do cliente, e os mantém estáveis no fd aceito.
- `SO_RCVTIMEO` e `SO_SNDTIMEO` aceitam `timeval` válido; zero desabilita o
  prazo. O daemon deve configurar ambos com limites finitos antes de E/S.
- A autorização consulta UID/GID/PID obtidos do kernel e a política instalada;
  a consulta não substitui DAC/LSM. Buffers, erros `-errno` e fechamento em
  falha seguem o contrato Linux x86-64.

## Condições para habilitar o adaptador

O adaptador só pode declarar suporte após implementar o transporte, ligar o
daemon ao VFS/socket ABI e executar testes CPL3 positivos e negativos em BIOS e
UEFI no QEMU local e NAS: conexão nomeada nos dois sentidos; credenciais
diferentes confirmadas em cada lado; UID não autorizado recusado; timeouts de
leitura e escrita; falha/encerramento sem travar o kernel. O canal dircache
precisa de schema tipado, limites, request-id e autorização por operação.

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

O daemon Linux exige que `statx` informe `STATX_MNT_ID` e que essa
instância da montagem corresponda à entrada em `/proc/self/mountinfo`.
O CarlIO ainda precisa fornecer uma identidade de montagem verificável
para um backend protegido que atenda ao ADR 0002.
[Regressão e Clippy no host](reports/logs/protected-volume-mount-id-host.log).

[Recusa de bootstrap em CPL3 e evidências de ABI](../carlio-os/reports/fase-5-pegasusds.md#bootstrap-do-daemon-atual-em-cpl3)

[Fechamento da superfície ABI v1 e gates restantes](reports/abi-carlio-v1-20261205.md)
