# Changelog

Mudanças relevantes do Pegasus DS serão registradas aqui conforme
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e Conventional Commits.

## [Não lançado]

### Adicionado
- Política SELinux dedicada para a unit do Pegasus DS, exercitada em AlmaLinux 9.9, e ensaios descartáveis de recuperação LUKS2, SQLite e OpenBao.
- Enquadramento LDAP com limite antes da leitura do corpo e regressões de truncamento e sucessão de quadros.
- Testes de invariantes de autorização e canonicalização com medição de cobertura do domínio.
- Decodificador LDAPv3 limitado para Bind simples, Search por presença e Unbind.
- IPC Linux v1 no pegasusd com credenciais do kernel, mapeamento local de UIDs e transações SQLite auditadas.
- Modelo de identidade com IDs estáveis, grupos diretos, atributos validados e política local de autorização.
- Backend SQLite com migrações versionadas e auditoria no mesmo commit, disponível pela feature `sqlite` do core.
- ADRs do diretório transacional e do perfil de criptografia em repouso com custódia e rotação.
- Crates base `pegasus-core`, `pegasus-ldap`, `pegasus-sys` e `pegasus-integration`, ainda sem serviços de produção.
- Interface `KernelAbi`, flags de integração opt-in, backend de cache nulo e fallback standalone.
- Gerador de configuração `pegasusds-install`, inventário `KERNEL_CONTRACT.md` e relatório STRIDE inicial.

### Alterado
- Checklist inicial e índice por área facilitam a consulta ao contrato técnico em `AGENTS.md`.
- Painel e documentação registram os gates do checkout versionado e as provas de desenvolvimento em CPL3 e dircache no CarlIO OS.
- Projeto relicenciado sob GNU GPL versão 3 (GPL-3.0-only); repositório destinado a ser público.

### Adicionado
- Workspace Rust inicial com crates de protocolo e domínio e binário `pegasusd`.
- Roadmap versionado e painel interativo local em `progress/html/`.
