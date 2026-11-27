# Fases de implementação do Pegasus DS

Este roadmap divide a entrega em etapas verificáveis. O estado inicial é
**planejado**; nenhuma capacidade de protocolo, produção ou compatibilidade com
AD DS é declarada como entregue apenas por existir o scaffold.

## Fase 0 — Fundação e governança (em andamento)

- [x] Criar workspace Rust, toolchain estável fixada por versão e crates sem `unsafe`.
- [x] Definir contrato de contribuição e fonte do kernel CarlIO OS.
- [x] Criar roadmap e painel de progresso.
- [x] Definir licença final, política de releases, proprietários e CI inicial.
- [x] Adicionar configuração versionada de `cargo-deny` e geração de SBOM no CI.
- [ ] Validar auditoria e geração de SBOM na primeira execução completa do CI.
- [x] Criar crates-base de sistema, core, LDAP e integração com contratos pendentes explicitados.
- [x] Registrar inventário de syscall requerido e análise STRIDE inicial.

**Saída:** builds locais reproduzíveis, governança aprovada e pipeline básico.

Consulte a [política de releases](RELEASES.md) para os gates do CI e suas evidências.

## Fase 1 — Domínio de identidade e armazenamento

- [x] Definir modelo de domínio, identificadores estáveis, grupos e atributos (ADR 0007).
- [x] Especificar autorização, ciclo de vida e invariantes de auditoria (ADR 0003).
- [x] Propor diretório `/var/lib/pegasusds` em volume ext4 dedicado; Core usa APIs userspace (ADR 0001).
- [x] Registrar PostgreSQL como candidato transacional e LUKS2/gestão equivalente para criptografia em repouso (ADR 0001; seleção/integração pendentes).
- [x] Definir systemd como gerenciador Linux base e registrar unidade de referência com dependência da montagem (ADR 0001).
- [ ] Validar unidade, usuário/grupo, hardening e falha fechada em host de teste; integrar instalação/atualização no `pegasusds-install`.
- [ ] Aprovar backend após benchmark, revisão de dependências e desenho de migrações/recuperação.
- [x] Validar checkpoint local de diagnóstico com restauração de papéis e rejeição de gravação parcial.
- [ ] Definir gestão/rotação/recuperação de chaves e retenção operacional.
- [ ] Implementar autorização SELinux para objetos do diretório e validar política e confinamento em VM AlmaLinux enforcing (ADR 0008).
- [ ] Criar testes de propriedades e cenários de concorrência.

**Saída:** operações locais determinísticas e persistência recuperável, sem
exposição de credenciais em texto plano.

## Fase 2 — LDAP v3 e API de diretório

- [ ] Especificar subconjunto LDAP suportado, schema, controles e limites.
- [ ] Implementar parser limitado, TLS 1.3 obrigatório e autorização por operação.
- [ ] Criar suíte de conformidade, interoperabilidade e fuzzing.

**Saída:** consultas e operações documentadas com evidências de conformidade.

## Fase 3 — Autenticação e descoberta

- [x] Registrar Kerberos v5 como protocolo de autenticação de usuários alvo; TLS 1.3 para canais externos, GSSAPI como mecanismo LDAP candidato e mTLS para replicação (ADR 0001).
- [ ] Implementar Kerberos v5/GSSAPI e ciclo de vida seguro de tickets; a decisão registrada não representa suporte implementado.
- [x] Definir SDDM/Linux-PAM como ponto futuro de login para sessões KDE Plasma e registrar gates de segurança (ADR 0002; sem módulo instalável).
- [ ] Implementar autenticação Kerberos e resolução/autorização de contas locais antes do adaptador PAM; manter ativação desabilitada até testes em VM e revisão.
- [ ] Publicar descoberta DNS/SRV e integrar sincronização NTP monitorada.
- [ ] Definir rotação de chaves, mitigação de replay e recuperação de nós.

**Saída:** autenticação e descoberta interoperáveis, com falha fechada.

## Fase 4 — Administração, políticas e clientes

- [ ] Definir API administrativa autenticada, auditada e de escopo limitado.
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

## Critérios de avanço

Uma fase só pode ser marcada como concluída quando seus critérios de saída,
documentação e verificações de segurança estiverem registrados em PR. Bloqueios,
dependências externas e waivers devem apontar para ADR ou registro em
`docs/waivers/`. O painel `progress/html/` é gerado a partir deste roadmap e
da árvore de dependências Cargo com `python3 scripts/update-progress.py`.
