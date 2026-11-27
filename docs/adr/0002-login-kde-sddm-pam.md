# ADR 0002: login KDE Plasma via SDDM e Linux-PAM

- **Estado:** proposta para implementação em etapas
- **Data:** 2026-11-22
- **Seções do contrato:** AGENTS.md 2, 3, 5, 6, 8, 9, 10 e 11

## Contexto

KDE Plasma usa SDDM para iniciar sessões gráficas; a autenticação do login é
delegada à pilha Linux-PAM configurada no host. Não existe uma API de login
própria do Plasma que o Pegasus deva contornar. No estado atual, `pegasusd` é
somente um scaffold: não valida credenciais, não implementa Kerberos, não
fornece NSS nem expõe um endpoint de autenticação. A flag `pam_hook` é apenas
configuração inerte.

Um módulo PAM participa de uma pilha de autenticação compartilhada por serviços
do sistema. Habilitá-lo sem backend funcional poderia impedir logins gráficos
ou de console. O módulo também recebe material de autenticação e precisa tratar
cuidadosamente falhas, limites de tempo e dados sensíveis.

## Decisão

- O ponto de integração para sessão KDE será a pilha Linux-PAM chamada pelo
  SDDM; não será criado plugin específico do Plasma.
- O fluxo será desenvolvido em etapas: backend de autenticação Pegasus com
  Kerberos v5; mapeamento de identidade e conta Linux; adaptador PAM limitado a
  autenticação/conta; empacotamento e configuração SDDM opt-in; validação em VM
  descartável com caminho de recuperação por conta local.
- A integração não será habilitada nem instalada automaticamente. A pilha PAM
  existente do host deve permanecer intacta por padrão, e uma falha ou
  indisponibilidade do Pegasus nunca pode virar sucesso de autenticação.
- Não será criado protocolo proprietário que envie senhas em texto claro ao
  `pegasusd`. O mecanismo para adquirir/verificar credenciais e obter tickets
  precisa ser decidido junto à implementação Kerberos e à matriz de versões das
  distribuições Linux suportadas.
- O módulo PAM será uma fronteira de integração isolada. A escolha entre C e
  Rust, símbolos PAM suportados, operações PAM implementadas, propriedade dos
  buffers e limpeza de segredos será registrada antes do código do módulo. Não
  se pode ampliar a allowlist de `unsafe` sem as aprovações da seção 11 do
  contrato.
- O instalador não editará `/etc/pam.d/sddm` nem criará symlinks de ativação
  enquanto o módulo e o backend não estiverem implementados, empacotados e
  testados. A configuração futura deverá ser explícita, reversível e preservar
  a pilha local existente.

## Contrato funcional futuro

1. O SDDM encaminha a transação de autenticação para Linux-PAM.
2. O módulo Pegasus valida argumentos e limites e delega a verificação ao
   mecanismo Kerberos aprovado, sem registrar senha, ticket ou resposta de
   autenticação.
3. A fase de conta confirma que a identidade está habilitada e autorizada para
   login interativo segundo política explícita.
4. Falhas de rede, serviço, política ou versão retornam erro PAM apropriado e
   nunca concedem acesso. A pilha existente mantém o comportamento de contas
   locais conforme a política do operador.
5. A abertura da sessão continua usando os módulos padrão da distribuição
   (incluindo `pam_systemd` quando aplicável); o Pegasus não cria sessões nem
   concede privilégios locais por associação ao domínio.

## Critérios antes de ativar

- especificar versões/extensões Kerberos e matriz de SDDM/Linux-PAM suportada;
- implementar autenticação e resolução de identidade sem dependência circular
  com a sessão gráfica;
- definir limites, timeouts, mitigação de brute force/replay e auditoria sem
  segredos;
- testar sucesso, senha incorreta, usuário desconhecido, conta bloqueada,
  KDC indisponível, timeout, falha do daemon, troca de senha e recuperação por
  conta local em VM descartável;
- revisar segurança e empacotamento; a instalação deve exigir opt-in e ter
  rollback documentado.

## Estado desta entrega

Este ADR e o roadmap registram a integração escolhida e seus gates. Ainda não
há módulo PAM funcional, suporte de login SDDM, backend Kerberos ou configuração
instalável. O scaffold não deve ser habilitado em um host de login.

## Referências

- Linux-PAM `pam_sm_authenticate(3)`:
  <https://man7.org/linux/man-pages/man3/pam_sm_authenticate.3.html>
- Linux-PAM `pam_start(3)` e contrato da conversa PAM:
  <https://man7.org/linux/man-pages/man3/pam_start.3.html>
- Documentação `pam_systemd`:
  <https://www.freedesktop.org/software/systemd/man/latest/pam_systemd.html>
