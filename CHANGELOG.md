# Changelog

Mudanças relevantes do Pegasus DS serão registradas aqui conforme
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e Conventional Commits.

## [Não lançado]

### Adicionado
- Crates base `pegasus-core`, `pegasus-ldap`, `pegasus-sys` e `pegasus-integration`, ainda sem serviços de produção.
- Interface `KernelAbi`, flags de integração opt-in, backend de cache nulo e fallback standalone.
- Gerador de configuração `pegasusds-install`, inventário `KERNEL_CONTRACT.md` e relatório STRIDE inicial.

### Alterado
- Projeto relicenciado sob GNU GPL versão 3 (GPL-3.0-only); repositório destinado a ser público.

### Adicionado
- Workspace Rust inicial com crates de protocolo e domínio e binário `pegasusd`.
- Roadmap versionado e painel interativo local em `progress/html/`.
