# Fases de implementação do Pegasus DS

Em 02/12/2026, **0 de 8 fases** atendem aos critérios de saída. A fundação
está em andamento. O checkout atual valida a base no host, e o CarlIO OS
registra provas de desenvolvimento para as fases 1 e 6.

## Fase 0 — Fundação e governança (em andamento)

- [x] Criar workspace Rust, toolchain fixada em stable e crates sem `unsafe`.
- [x] Definir contrato de contribuição e fonte do kernel CarlIO OS.
- [x] Criar roadmap e painel de progresso.
- [x] Fixar a licença em [GPL-3.0-only](../LICENSE).
- [ ] Definir política de releases, proprietários e CI inicial.
- [ ] Adicionar configuração versionada de `cargo-deny` e SBOM.
- [x] Criar crates-base de sistema, core, LDAP e integração com contratos pendentes explicitados.
- [x] Registrar inventário de syscall requerido e análise STRIDE inicial.

**Saída:** builds locais reproduzíveis, governança aprovada e pipeline básico.

## Fase 1 — Domínio de identidade e armazenamento

O daemon Linux oferece IPC local autenticado sobre o diretório persistente.
A prova anterior em CPL3 cobriu o diretório em memória. A homologação de
destino segue o [perfil AlmaLinux](../deploy/almalinux/README.md).
O ensaio em VM descartável no NAS/KVM confirmou bootstrap com SELinux
enforcing, escopo Transit, rotação LUKS2, recuperação de transação
interrompida e restauração de backup sintético. Ensaios adicionais
confirmaram recuperação do cabeçalho LUKS2, rollback após queda abrupta
da VM e confinamento da unit no domínio SELinux dedicado. O aceite ainda
exige validar a unit em enforcing na instalação de destino, recuperar o OpenBao com custodiantes independentes, restaurar o
cabeçalho cifrado sob custódia e ensaiar backup e queda da VM com a carga
do destino. [Relatório e evidências](../reports/homologacao-almalinux.md)

- [x] Implementar identidades, IDs estáveis, grupos diretos e atributos validados.
- [x] Especificar e implementar autorização local, ciclo de vida e invariantes de auditoria. [ADR 0001](adr/0001-diretorio-transacional.md)
- [x] Implementar armazenamento SQLite e migrações atômicas, validados com dados sintéticos no host. [Crate e testes](../crates/storage/README.md)
- [x] Definir o perfil de criptografia em repouso, custódia, rotação e recuperação de chaves. [ADR 0002](adr/0002-criptografia-em-repouso.md)
- [x] Integrar a autenticação local Linux e o backend ao daemon. [Protocolo IPC v1](protocols/local-ipc-v1.md)
- [ ] Aprovar retenção e homologar a trilha externa.
- [ ] Homologar criptografia, rotação, backup e recuperação transacional no volume de destino.
- [x] Testar invariantes de autorização, idempotência da canonicalização e limites de entrada. A crate de domínio atingiu 93,55% de cobertura de linhas. [Log](../reports/logs/fases-1-4-cobertura.log)

**Saída:** operações locais determinísticas e persistência recuperável, sem
exposição de credenciais em texto plano.

## Fase 2 — LDAP v3 e API de diretório (em andamento)

- [x] Entregar o decodificador BER e o enquadramento limitado de sessão. [Perfil e testes](protocols/ldap-v3-wire.md)

- [ ] Especificar subconjunto LDAP suportado, schema, controles e limites.
- [ ] Integrar o enquadramento ao listener com respostas, TLS 1.3, prazo de sessão e autorização por operação.
- [ ] Criar suíte de conformidade, interoperabilidade e fuzzing.

**Saída:** consultas e operações documentadas com evidências de conformidade.

## Fase 3 — Autenticação e descoberta

- [ ] Implementar Kerberos v5 e ciclo de vida seguro de tickets.
- [ ] Publicar descoberta DNS/SRV e integrar sincronização NTP monitorada.
- [ ] Definir rotação de chaves, mitigação de replay e recuperação de nós.

**Saída:** autenticação e descoberta interoperáveis, com falha fechada.

## Fase 4 — Administração, políticas e clientes

- [x] Documentar o escopo da administração local autenticada e auditada via IPC v1. [Contrato](protocols/local-ipc-v1.md#escopo-administrativo-local)
- [ ] Definir API administrativa remota autenticada, auditada e de escopo limitado.
- [ ] Criar agente CarlIO em userspace para receber políticas assinadas.
- [ ] Implementar atualização atômica, rollback e comportamento offline explícito.
- [ ] Avaliar SMB 3.x como serviço isolado, conforme requisitos e ameaças.

**Saída:** gerenciamento remoto controlado sem conceder privilégio implícito.

## Fase 5 — Replicação e alta disponibilidade

- [ ] Definir consistência, conflitos, quorum, recuperação e limites de atraso.
- [ ] Proteger replicação entre nós com mTLS e identidades distintas.
- [ ] Executar testes de caos e recuperação de desastre.

**Saída:** operação multi-nó auditável com comportamento de falha documentado.

## Fase 6 — Integração opcional com CarlIO Kernel Bridge

O perfil de serviço do CarlIO OS executou `pegasusd --dircache` em CPL3 em
BIOS e UEFI. O resultado cobre consulta ao cache e ciclo de vida do daemon
em imagem de diagnóstico. A homologação com revisões fixadas, NSS/PAM
e os requisitos para avaliar uma ponte adicional seguem abaixo e no
[contrato de kernel](../KERNEL_CONTRACT.md).

- [ ] Primeiro comprovar que APIs userspace do CarlIO OS não atendem ao caso.
- [ ] Propor ADR e contrato IPC versionado; validar a API na revisão do kernel.
- [ ] Obter aprovação humana explícita antes de qualquer alteração em
  `src/kernel_bridge/`.
- [ ] Limitar `unsafe` à allowlist aprovada e submeter a dois revisores.
- [ ] Testar em VMs CarlIO descartáveis e realizar auditoria de segurança.

**Saída:** ponte mínima, sem lógica de diretório ou acesso direto a hardware.

## Fase 7 — Endurecimento e lançamento

- [ ] Completar testes e2e, fuzzing contínuo, SBOM, assinatura e proveniência.
- [ ] Mapear evidências e lacunas para LGPD e ISO/IEC 27001.
- [ ] Fazer revisão externa de segurança e publicar matriz de compatibilidade.
- [ ] Definir SLOs, resposta a incidentes, backup e ciclo de suporte.

**Saída:** release com escopo de compatibilidade declarado e operação suportável.

## Evidências de validação

| Escopo | Resultado | Evidência |
| --- | --- | --- |
| Fases 1 e 2, árvore local sobre `594f0ae` em 02/12/2026 | Formatação, Clippy com warnings como erros, 21 testes e release com lockfile passaram. Cobertura de 93,55% das linhas da crate de domínio, medida por instrumentação do Rust e LLVM. | [Host](../reports/logs/fases-1-4-host.log) · [Cobertura de domínio](../reports/logs/fases-1-4-cobertura.log) |
| Fase 1 em desenvolvimento, host Linux com SQLite 3.54.0 | Testes da biblioteca cobrem reabertura e ciclo de vida, recusa e falha de auditoria, migração com rollback e provisionamento concorrente. | [Testes de armazenamento](../crates/storage/src/tests.rs) · [Validação dos tipos](../crates/domain/src/lib.rs) |
| Pegasus DS versionado, `51d72efbc849e9d39079d8c40d1410192ef0f4b7` | Em 27/11/2026, `cargo fmt --check`, `cargo test --workspace --all-features --offline` (5 testes) e `cargo clippy --offline --workspace --all-targets --all-features -- -D warnings` passaram no host. | Comandos reproduzíveis na raiz do Pegasus DS. |
| Diagnóstico de diretório em memória, árvore de desenvolvimento baseada em `51d72ef` | Operações de diretório em CPL3 e saída zero via `execve` em BIOS e UEFI. | [Relatório](../../carlio-os/reports/fechamento-carlioos-pegasus.md#base-do-kernel-validada-em-2026-11-27) · [BIOS](../../carlio-os/reports/logs/guardas-20261127-pegasus-ds-bios.log) · [UEFI](../../carlio-os/reports/logs/guardas-20261127-pegasus-ds-uefi.log) |
| Adaptador SEQPACKET e daemon, árvore de desenvolvimento baseada em `51d72ef` | 16 testes do workspace no host. Em cada combinação de acelerador (QEMU/TCG local e QEMU/KVM no NAS) e firmware (BIOS e UEFI), o serviço respondeu a seis consultas e passou por dois ciclos de início e parada. | [Log do host](../../carlio-os/reports/logs/revisao-host-pegasus.log) · [Relatório do perfil de serviço](../../carlio-os/reports/validacao-dircache.md#validação-do-pegasusd-no-perfil-de-serviço) |

Os relatórios de integração estão no checkout do CarlIO OS em
`abab0a7e0fc894a83cb3600e376b68f6b337f7e4`. Para homologar a integração,
publique a revisão exata do daemon e vincule o binário e os logs à revisão
do kernel usada na imagem. Registre a matriz no relatório de integração.

## Critérios de avanço

Uma fase só pode ser marcada como concluída quando seus critérios de saída,
documentação e verificações de segurança estiverem registrados em PR. Bloqueios,
dependências externas e waivers devem apontar para ADR ou registro em
`docs/waivers/`. O painel `progress/html/` é uma visualização do roadmap; seus
estados locais no navegador não alteram este registro versionado.
