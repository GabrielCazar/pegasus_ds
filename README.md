# Pegasus DS

Servidor corporativo de diretório em desenvolvimento, com Core em userspace e
integração controlada com CarlIO OS. O kernel hospedeiro oficial é
[`GabrielCazar/carlio-os`](https://github.com/GabrielCazar/carlio-os).

Este repositório contém o scaffold inicial do workspace Rust e um roadmap. LDAP,
Kerberos, armazenamento persistente, replicação e integração de kernel ainda
não estão implementados; não há compatibilidade de produção declarada.

O desenho proposto para armazenamento e autenticação está em
[`docs/adr/0001-persistencia-e-autenticacao.md`](docs/adr/0001-persistencia-e-autenticacao.md):
volume ext4 dedicado em `/var/lib/pegasusds`, candidato PostgreSQL, criptografia
de bloco com LUKS2 ou equivalente, TLS 1.3, Kerberos v5 e mTLS entre nós. A
unidade systemd de referência está em `deploy/systemd/pegasusd.service`. Essas
configurações ainda não são consumidas pelo binário nem instaladas pelo gerador.

## Estrutura inicial

- `crates/protocol`: tipos e contratos internos versionados.
- `crates/domain`: tipos básicos e regras puras de identidade.
- `services/pegasusd`: ponto de entrada do serviço em ring 3.
- `crates/pegasus-core`, `crates/pegasus-ldap`, `crates/pegasus-sys` e `crates/pegasus-integration`: fronteiras iniciais, sem suporte de produção.
- `KERNEL_CONTRACT.md` e `docs/SECURITY_REPORT.md`: requisitos pendentes e estado de segurança.
- `clients/pegasusds-install`: gerador de configuração para revisão; não instala units.
- `docs/IMPLEMENTATION_PHASES.md`: fases, entregáveis e critérios de avanço.
- `progress/html/index.html`: mapa de fases, tarefas e dependências.
- `docs/OFFLINE_BUNDLE.md`: inventário offline e revisão de referência CarlIO OS.
- `AGENTS.md`: contrato técnico e regras de contribuição.

## Requisitos e execução

Instale a toolchain Rust indicada em `rust-toolchain.toml` e execute na raiz:

```sh
cargo run -p pegasusd
```

Abra `progress/html/index.html` no navegador. Para atualizar o painel a partir
do roadmap e do lockfile, execute `python3 scripts/update-progress.py`.

## Documentação do projeto

- [Roadmap](ROADMAP.md) e [changelog](CHANGELOG.md).
- [Contribuição](CONTRIBUTING.md) e [código de conduta](CODE_OF_CONDUCT.md).

## Licença

O Pegasus DS é distribuído sob a GNU General Public License, versão 3, apenas
(GPL-3.0-only). Consulte o arquivo [`LICENSE`](LICENSE) para os termos completos.

Leia `AGENTS.md` integralmente antes de contribuir. Mudanças em
`src/kernel_bridge/` exigem aprovação humana explícita.
