# Changelog

Mudanças relevantes do Pegasus DS serão registradas aqui conforme
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e Conventional Commits.

## [Não lançado]

### Documentado
- SELinux em modo enforcing como base da autorização de produção (ADR 0008).
- Modelo de identidade com IDs estáveis, vínculos de grupo e projeção POSIX (ADR 0007).
- Matriz de autorização, transições de conta e invariantes de auditoria e recuperação no ADR 0003.
- Licença GPL-3.0-only confirmada e política de releases, revisão e responsabilidades registrada.
- Inventário do pacote offline, revisão de referência do CarlIO OS e diagrama de dependências até o lançamento.
- Proposta de persistência em volume ext4 com criptografia em repouso e protocolos de autenticação/transporte; roadmap atualizado com os marcos correspondentes.
- systemd definido como gerenciador base Linux, com unidade de serviço de referência e dependência explícita de montagem.
- SDDM/Linux-PAM definido como integração futura de login para KDE Plasma; ativação depende do backend Kerberos, autorização de conta e testes de recuperação (ADR 0002).

### Adicionado
- Serviço opt-in de dircache v1 no pegasusd com resolução POSIX provisionada e transporte SOCK_SEQPACKET.
- Fronteira transacional no Core para entregar alterações e auditoria ao mesmo commit, com teste de falha antes da publicação local.
- Checkpoint local de diagnóstico do diretório, com formato versionado, validação de recuperação e publicação atômica em Unix.
- Perfis AlmaLinux 9 para servidor IdM e estação Plasma com SSSD, além de verificação TLS, LDAP/GSSAPI e Kerberos.
- CI inicial com formatação, Clippy, testes, build de release, auditoria via cargo-deny e SBOMs CycloneDX.
- Perfis de referência Samba e NFSv4 para homes de rede e cliente Linux de cópia offline.
- Diretório em memória com permissões por papel, auditoria de decisões e adaptador interno para operações LDAP tipadas.
- Crates base `pegasus-core`, `pegasus-ldap`, `pegasus-sys` e `pegasus-integration`, ainda sem serviços de produção.
- Interface `KernelAbi`, flags de integração opt-in, backend de cache nulo e fallback standalone.
- Gerador de configuração `pegasusds-install`, inventário `KERNEL_CONTRACT.md` e relatório STRIDE inicial.

### Alterado
- Painel de progresso com navegação para o Pegasus FS e o painel geral na árvore do Patmos.
- Painel de progresso gerado pelo roadmap e pelo Cargo, com mapa de tarefas e fases expansíveis.
- Projeto relicenciado sob GNU GPL versão 3 (GPL-3.0-only); repositório destinado a ser público.

### Adicionado
- Serviço opt-in de dircache v1 no pegasusd com resolução POSIX provisionada e transporte SOCK_SEQPACKET.
- Checkpoint local de diagnóstico do diretório, com formato versionado, validação de recuperação e publicação atômica em Unix.
- Workspace Rust inicial com crates de protocolo e domínio e binário `pegasusd`.
- Roadmap versionado e painel interativo local em `progress/html/`.
