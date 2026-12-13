# Builds e releases do Pegasus DS

O [pipeline de CI](../.github/workflows/ci.yml) valida alterações e produz
candidatos internos para Linux x86-64. A política de promoção abaixo
aguarda aprovação do mantenedor.

## Responsáveis e aprovação

| Função | Responsabilidade | Designação |
| --- | --- | --- |
| Mantenedor do Pegasus DS | Aprovar escopo, matriz de compatibilidade e promoção do candidato | Pendente |
| Revisor independente | Conferir o PR, os gates e a correspondência entre código e evidências | Designado por PR |
| Responsável pela segurança | Revisar dependências e incidentes, validar assinatura e gestão de chaves | Pendente |
| Responsável pela integração com CarlIO OS | Validar as revisões do daemon e do kernel quando o escopo incluir CarlIO OS | Pendente |

Aplique o [contrato do projeto](../AGENTS.md), incluindo as duas revisões
qualificadas para mudanças nas fronteiras privilegiadas. Registre as
designações, aprovações e evidências no PR ou no registro de release.

## Candidato Linux

O pipeline verifica formatação, Clippy, testes e o grafo de dependências de
`x86_64-unknown-linux-gnu`. A configuração [cargo-deny](../deny.toml)
verifica avisos RustSec, pacotes retirados do registro, licenças e origens.
A exceção Zlib cobre somente `foldhash 0.2.0`, via `hashbrown`. Preserve o
aviso de licença na redistribuição aplicável. A aceitação formal segue o
§5.3 do contrato. A auditoria sem filtro também inclui o grafo WebAssembly,
cuja dependência `unicode-ident` exige aprovação para Unicode-3.0 antes
de incluir esse alvo no escopo de release.

O lockfile usa `rusqlite 0.41.1` e `libsqlite3-sys 0.39.1`, versão
corrigida segundo o [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html).
O perfil Linux carrega o SQLite dinamicamente. O CI compila o SQLite
3.54.1 a partir do arquivo oficial com hash fixado. O serviço exige
SQLite 3.54.0 ou superior em execução e verifica esse piso antes de abrir
o banco. A promoção depende de homologar a biblioteca carregada no destino.

Execute na raiz do Pegasus DS com Rustup, SQLite 3.54.0+, compilador C,
linker, binutils, pkg-config e ferramentas GNU:

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo install --locked cargo-deny --version 0.22.2
cargo deny --locked --workspace --all-features --target x86_64-unknown-linux-gnu check
cargo install --locked cargo-cyclonedx --version 0.5.9
bash scripts/build-candidate.sh
(cd target/ci-candidate && sha256sum --check SHA256SUMS)
```

O script compila duas vezes a partir do mesmo checkout, com diretórios de
build vazios e o mesmo ambiente, e compara os dois executáveis byte a byte.
O candidato contém `pegasusd`, `pegasusds-install`, os SBOMs CycloneDX 1.5
das respectivas crates, o inventário de build e `SHA256SUMS`. Os SBOMs
cobrem o grafo do Cargo. O inventário registra a versão do SQLite nativo
via pkg-config e as bibliotecas declaradas pelos ELFs. A reprodução em
outro ambiente exige preservar também a imagem do runner e as versões dos
pacotes nativos.

## Promoção

1. Identifique a versão do candidato e o commit íntegro de origem. Vincule
   relatório de validação, changelog e matriz de compatibilidade à mesma
   revisão. Informe a origem, a versão e a licença dos componentes nativos
   do ambiente de destino.
2. Verifique os gates do escopo declarado no ambiente de destino. Registre
   as aprovações independentes e os riscos aceitos pelo mantenedor.
3. Gere e verifique a assinatura e a proveniência vinculadas aos hashes
   dos artefatos. Registre a origem verificável, as instruções de validação
   e o local de retenção dos artefatos, SBOMs e evidências. Mantenha as
   chaves em custódia externa ao repositório e ao CI.
4. Após aprovação, identifique a versão por tag `vMAJOR.MINOR.PATCH` e
   distribua pelos destinos autorizados. Conserve a licença GPL-3.0-only
   vigente e os avisos aplicáveis.

A assinatura, a proveniência verificável, a retenção de longo prazo e a
homologação de destino continuam sendo gates de promoção. O CI guarda os
arquivos da execução como candidatos, com a retenção configurada no
repositório.
