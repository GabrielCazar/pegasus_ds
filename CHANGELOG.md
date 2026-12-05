# Changelog

Mudanças relevantes do Pegasus DS serão registradas aqui conforme
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e Conventional Commits.

## [Não lançado]

### Adicionado
- Codificação BER limitada de respostas LDAP para Bind e Search, incluindo atributos com valores binários e projeção `typesOnly`.
- Harness e corpus sintético para fuzzing do decodificador e do enquadramento LDAP.
- Fluxo de validação em CI com auditoria de dependências e geração de SBOM para candidatos a release.
- Matriz de compatibilidade, mapa de controles de proteção de dados e guia de operação, incidentes, backup e recuperação.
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
- Contrato CarlIO alinhado às provas CPL3 de AF_UNIX/SOCK_STREAM, accept acordável com timeout e SO_PEERCRED bilateral; integração do daemon SQLite e backend de volume protegido seguem pendentes.
- O backend SQLite usa rusqlite 0.41.1 e exige SQLite 3.54.0 ou superior em execução antes de abrir o banco.
- O IPC local aplica um prazo total de dois segundos para transmitir cada resposta após processar a operação.
- Checklist inicial e índice por área facilitam a consulta ao contrato técnico em `AGENTS.md`.
- Painel e documentação registram os gates do checkout versionado e as provas de desenvolvimento em CPL3 e dircache no CarlIO OS.
- Projeto relicenciado sob GNU GPL versão 3 (GPL-3.0-only); repositório destinado a ser público.

### Adicionado
- Workspace Rust inicial com crates de protocolo e domínio e binário `pegasusd`.
- Roadmap versionado e painel interativo local em `progress/html/`.
