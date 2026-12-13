# Matriz de compatibilidade do Pegasus DS

Registro de evidências de 03/12/2026. Cada resultado vale para o cenário
e os artefatos do ensaio vinculado. A homologação de destino e os critérios
de lançamento continuam no [roteiro de implementação](../IMPLEMENTATION_PHASES.md).

## Linux

| Perfil e versão | Cenário | Resultado e evidência |
| --- | --- | --- |
| Host Linux, SQLite 3.54.0, árvore sobre `594f0ae` | Biblioteca de diretório transacional | Os testes cobriram reabertura, autorização, falha de auditoria, migração com rollback e provisionamento concorrente. [Log do host](../../reports/logs/fases-1-4-host.log) · [Testes de armazenamento](../../crates/storage/src/tests.rs) |
| Linux x86-64, SQLite 3.54.0 no host | Backend e piso em execução | Suíte do workspace validada. A abertura e reabertura passaram com SQLite 3.54.0. SQLite 3.50.2 foi recusado antes de criar o banco. AlmaLinux e CarlIO OS ainda requerem homologação desta revisão. [Evidência do host](../../reports/logs/sqlite-354-host-20261204.log) |
| AlmaLinux 9.9 x86-64, SQLite 3.34.1 da imagem inicial | Primeiro ensaio NAS/KVM do perfil de criptografia | A VM iniciou em SELinux enforcing. O ensaio parou antes de formatar LUKS2. O perfil daquele ensaio exigia SQLite 3.38 ou superior para as migrações. [Relatório inicial](../../reports/homologacao-almalinux.md#resultado-parcial-no-naskvm) |
| AlmaLinux 9.9 x86-64, SQLite 3.50.2 dedicado, OpenBao 2.7.0 | Criptografia e recuperação em VM descartável no NAS/KVM | Passaram a abertura do volume, a rotação, a recusa de credencial revogada, a recuperação do SQLite e a restauração de cópia sintética, com recusa de adulteração. O cabeçalho LUKS2, a queda da VM e o OpenBao persistente foram exercitados em ensaios adicionais. Permanecem abertas a custódia independente e a proteção por envelope em escala de destino. [Relatório de recuperação](../../reports/homologacao-almalinux.md#ensaios-de-recuperação-em-vm-descartável) |
| AlmaLinux 9.9 x86-64, daemon de release da árvore sobre `af95e1d`, NAS/KVM BIOS e UEFI em 03/12 | Regressão do IPC v1 com prazo total de resposta | A unit executou em SELinux enforcing, a consulta autorizada passou, os clientes fora da política ou sem vínculo foram recusados e a desmontagem parou a unit e removeu o socket. A expiração do prazo foi exercitada no host. [Relatório](../../reports/homologacao-almalinux.md#regressão-do-ipc-em-03122026) · [Hashes e marcadores do NAS](../../reports/logs/ipc-prazo-nas-20261203.log) |

## CarlIO OS

| Perfil e versão | Cenário | Resultado e evidência |
| --- | --- | --- |
| CarlIO OS `abab0a7e` e daemon de desenvolvimento baseado em `51d72ef`, QEMU local e NAS/KVM em BIOS e UEFI | Cache de identidades em CPL3, `pegasusd --dircache` com `SOCK_SEQPACKET` | Consultas ao cache e ciclo de vida do endpoint passaram nos ensaios de desenvolvimento. A homologação exige artefatos reproduzíveis com revisões fixadas. [Contrato e evidência](../../KERNEL_CONTRACT.md#contrato-consultado-e-prova-de-desenvolvimento) |
| CarlIO OS com alterações locais sobre `f424029a`, QEMU local e NAS/KVM em BIOS e UEFI | Primitivas de arquivo requeridas pelo SQLite em CPL3 | Escrita posicional, truncamento e locking passaram com a ISO identificada. [Relatório de ABI](../../../carlio-os/reports/fase-5-pegasusds.md#operações-de-arquivo-para-sqlite-em-cpl3) |
| CarlIO OS com a ISO da prova de ABI e daemon `594f0ae` via `git archive`, QEMU local em BIOS e UEFI | Bootstrap do daemon em ext4 descartável | O daemon recusou a ausência do perfil LUKS2/SELinux e saiu antes da abertura do SQLite. A tentativa do mesmo cenário no NAS parou no envio dos artefatos. [Relatório de bootstrap](../../../carlio-os/reports/fase-5-pegasusds.md#bootstrap-do-daemon-atual-em-cpl3) |
| CarlIO OS, fixture libsqlite3 no VFS com overlay em RAM, QEMU local e NAS em BIOS e UEFI | Transação da biblioteca em CPL3 | Commit, reabertura da conexão e rollback passaram no mesmo boot. O ensaio registrou `EISDIR` ao abrir o diretório do journal para sincronização. Durabilidade após corte e remontagem, `SO_PEERCRED` no listener de fluxo e operação autenticada do daemon seguem como gates. [Relatório da fixture](../../../carlio-os/reports/fase-5-pegasusds.md#transação-da-biblioteca-sqlite-em-cpl3) |

## Protocolos e integração externa

| Perfil e versão | Cenário | Resultado e evidência |
| --- | --- | --- |
| IPC local v1, Unix stream no Linux | Identidade da conexão, leitura e mutação autorizada, auditoria e prazos | O perfil usa UID da conexão vinculado a uma identidade persistente. A cobertura operacional consta nas linhas de Linux. [Contrato IPC v1](../protocols/local-ipc-v1.md) |
| Codec LDAPv3, BER de comprimento definido, RFC 4511 | Bind simples, Unbind e Search de presença com limites e codificação de respostas | O codec tem vetores unitários de requisição e resposta, enquadramento limitado a 16 KiB e corpus sintético para o parser. [Perfil e verificação](../protocols/ldap-v3-wire.md) |
| Serviço LDAPv3 | Sessão de rede com TLS 1.3, autenticação, autorização, schema e interoperabilidade | Listener e integração de sessão pendentes. [Fase 2](../IMPLEMENTATION_PHASES.md#fase-2--ldap-v3-e-api-de-diretório-em-andamento) |
| Kerberos v5, DNS/SRV, NTP e SMB 3.x | Tickets, descoberta, monitoramento do tempo e interoperabilidade de recursos | Protocolos-alvo. Implementação e ensaios de interoperabilidade seguem nos respectivos [gates](../IMPLEMENTATION_PHASES.md). |
