# Pegasus DS

Servidor corporativo de diretório em desenvolvimento, com Core em userspace e
integração controlada com CarlIO OS. O kernel hospedeiro oficial é
[`GabrielCazar/carlio-os`](https://github.com/GabrielCazar/carlio-os).

No branch `carlio_os`, o workspace contém a base de tipos de identidade e
protocolo, os contratos de integração e o ponto de entrada `pegasusd`. O
CarlIO OS registrou testes de diretório em memória e do serviço de cache de
identidades em CPL3 com uma árvore de desenvolvimento do Pegasus DS. A
[matriz de evidências](docs/IMPLEMENTATION_PHASES.md#evidências-de-validação)
identifica as revisões e os testes executados. O armazenamento transacional
local está integrado ao [pegasusd](services/pegasusd/README.md) por IPC
autenticado no Linux. LDAP em rede, Kerberos, replicação e homologação no
volume de destino seguem a matriz de gates.

## Estrutura inicial

- `crates/protocol`: tipos e contratos internos versionados.
- `crates/domain`: tipos e regras puras de identidade, grupos e autorização.
- [Armazenamento local](crates/storage/README.md): transações, migrações e auditoria.
- `services/pegasusd`: ponto de entrada do serviço em ring 3.
- `crates/pegasus-core`, `crates/pegasus-ldap`, `crates/pegasus-sys` e `crates/pegasus-integration`: fronteiras iniciais, sem suporte de produção.
- `KERNEL_CONTRACT.md` e `docs/SECURITY_REPORT.md`: requisitos pendentes e estado de segurança.
- `clients/pegasusds-install`: gerador de configuração para revisão; não instala units.
- [Roadmap](docs/IMPLEMENTATION_PHASES.md) com fases, evidências e critérios de avanço.
- [Painel de progresso](progress/html/index.html) com marcos verificados e acompanhamento pessoal.
- `AGENTS.md`: contrato técnico e regras de contribuição.

## Requisitos e execução

Instale a toolchain Rust indicada em `rust-toolchain.toml`. Para testar todo o
workspace no host, instale também a biblioteca de desenvolvimento do SQLite.
Execute o ponto de entrada do daemon na raiz:

```sh
cargo run -p pegasusd
```

Na revisão atual, esse comando exibe a mensagem de inicialização e encerra.
Abra `progress/html/index.html` no navegador ou sirva a raiz do repositório
por HTTP e acesse `/progress/html/`. O painel exibe os marcos versionados e
guarda as marcações pessoais no navegador. Para navegar também pelos relatórios
do CarlIO OS via HTTP, sirva a raiz do Patmos e acesse
`/pegasus_ds/progress/html/`.

## Licença

O Pegasus DS é distribuído sob a GNU General Public License, versão 3, apenas
(GPL-3.0-only). Consulte o arquivo [`LICENSE`](LICENSE) para os termos completos.

Leia `AGENTS.md` integralmente antes de contribuir. Mudanças em
`src/kernel_bridge/` exigem aprovação humana explícita.
