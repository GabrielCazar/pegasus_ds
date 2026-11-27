# ADR 0008 — Autorização baseada em SELinux

## Contexto

O protótipo decide permissões por papéis fixos no Core. O modelo persistente
precisa aplicar uma política central às operações LDAP, à administração e ao
acesso a recursos locais. O [ADR 0003](0003-autorizacao-diretorio.md) define
o comportamento inicial, a revogação e a auditoria.

## Decisão

Usar SELinux em modo enforcing como base da autorização de produção no Linux.
A política versionada usa Type Enforcement para confinar serviços e para
autorizar operações sobre objetos lógicos do diretório. A matriz do ADR 0003
é a referência para as permissões iniciais dessa política.

- **Identidade do solicitante.** O serviço resolve o identificador estável da
  conta autenticada em um perfil de segurança provisionado. Cada perfil tem
  um contexto definido pela política carregada no host. Grupos do diretório
  podem participar da seleção do perfil por mapeamento explícito, versionado
  e administrado pelo canal confiável. A associação a um grupo por si só não
  dá acesso. Contextos vindos do cliente são descartados.
- **Recurso e ação.** O Core deriva o contexto do alvo a partir de metadados
  confiáveis e traduz operações tipadas em classes e permissões da política.
  A política distingue acesso à própria conta, acesso a outra conta e
  administração de conta privilegiada. O Core determina vínculo de
  titularidade e limite do domínio de identidade por IDs estáveis, aplica
  ciclo de vida e verifica a sessão antes de usar a decisão SELinux.
- **Aplicação.** Para objetos lógicos, um gerenciador de objetos em userspace
  consulta a política SELinux carregada e aplica a decisão antes de divulgar
  dados ou confirmar mutações. Para arquivos, sockets e processos, o kernel
  aplica a política aos contextos reais e as permissões POSIX continuam
  aplicáveis. Um contexto lógico de conta não altera o contexto do daemon.
- **Recusa e revogação.** Produção recusa operações protegidas se SELinux
  estiver indisponível, em modo permissive, ou se o módulo, o mapeamento ou a
  decisão não puderem ser validados. Um perfil ou domínio permissivo também
  é incompatível com o gate de produção. Mudanças de perfil invalidam sessões
  afetadas conforme o ADR 0003. Recarga de política invalida decisões
  anteriores. A revisão do mapeamento e a geração da política avaliada
  precisam estar vigentes antes de divulgar dados ou confirmar uma escrita.
- **Auditoria.** O diretório registra a revisão da política, IDs estáveis e
  resultado junto à auditoria transacional do ADR 0003. As recusas AVC do
  host servem para diagnóstico e correlação. A trilha do diretório também
  registra recusas que acontecem antes de consultar SELinux.

## Alternativas consideradas

Usar apenas os papéis do Core deixaria a autorização lógica independente
da política do host. Confinar apenas o daemon com SELinux limitaria seus
acessos ao sistema, mas todas as requisições remotas ainda usariam o contexto
do mesmo processo para ações locais. A decisão por objeto lógico permite
distinguir as contas autenticadas dentro do daemon.

## Consequências

A primeira integração terá como alvo o perfil AlmaLinux. O módulo SELinux,
os tipos para serviços e dados, as classes do diretório e o gerenciador de
objetos precisam ser implementados e validados em VM. O protótipo em memória
continua como diagnóstico. O perfil CarlIO OS exige uma integração de
autorização aprovada e validada antes da ativação em produção.

A aceitação em modo enforcing deve reproduzir todas as células da matriz
do ADR 0003 e verificar recusa com contexto inválido, conta de outro domínio,
política ausente ou permissiva e recarga durante uma operação. Deve também
verificar que revogação invalida sessões, que o daemon permanece confinado
e que Samba e NFS expõem somente os recursos autorizados, com os rótulos
preservados após restauração.

[Documentação do SELinux no RHEL 9](https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/9/html/using_selinux/getting-started-with-selinux_using-selinux)
