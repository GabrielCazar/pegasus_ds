# Governança e releases do Pegasus DS

O código do projeto adota [GPL-3.0-only](../LICENSE). A licença declarada no
[workspace Cargo](../Cargo.toml) é herdada por todas as crates do projeto.
A política de licenças e origens de dependências está em [deny.toml](../deny.toml).

## Responsáveis

O mantenedor inicial, `@GabrielCazar`, responde pelo código, pela triagem de
segurança e pela aprovação e publicação de releases. O [CODEOWNERS](../.github/CODEOWNERS)
registra essa atribuição. O mantenedor designa revisores adicionais conforme o
escopo da mudança. Aplicam-se a revisão independente do autor, os dois revisores
qualificados para mudanças de alto risco e a aprovação humana da ponte de kernel
previstos nas seções 9 e 11 do [contrato técnico](../AGENTS.md).

## Versões e publicação

- Use SemVer e tags Git assinadas `vMAJOR.MINOR.PATCH`. Antes da versão 1.0,
  reserve o incremento de `MINOR` para mudanças incompatíveis e descreva a
  migração no changelog. Candidatas podem usar sufixos como `-rc.1`.
- Prepare a versão em revisão. Alinhe os manifestos e o lockfile ao número da
  tag, atualize o [changelog](../CHANGELOG.md) e declare as interfaces, os alvos
  e os cenários de compatibilidade efetivamente verificados.
- Antes de publicar, valide o CI e os gates aplicáveis ao escopo da entrega.
  Registre o commit, a toolchain, o target, as features e o perfil do build.
  Verifique a reprodução do build e arquive código-fonte correspondente,
  artefatos, SBOMs da configuração distribuída, SHA-256, assinaturas, proveniência
  e evidências dos gates junto à versão. Conserve esse conjunto enquanto a
  versão estiver disponível.
- O mantenedor aprova a entrega e publica pelo canal privado autorizado no
  [contrato do Patmos](../../AGENTS.md). Uma versão publicada conserva a mesma
  tag e os mesmos artefatos. Correções saem em nova versão.

## CI e SBOM

O [workflow inicial](../.github/workflows/ci.yml) usa Linux x86-64 e roda
formatação, Clippy estrito, testes, auditoria de dependências e build de
release. O CI usa a toolchain fixada e todas as features do workspace. A cada
execução bem-sucedida, anexa por 30 dias os SBOMs CycloneDX 1.5 em JSON, um por
crate. O escopo é o workspace Rust para o alvo e as features do CI.
Uma distribuição com outra configuração deve gerar os SBOMs correspondentes
e inventariar também componentes distribuídos fora do Cargo.

Para executar a auditoria e gerar o inventário do CI na raiz do Pegasus DS:

```sh
cargo install --locked cargo-deny@0.19.9 cargo-cyclonedx@0.5.9
cargo deny --locked check
cargo metadata --format-version 1 --locked --all-features \
  --filter-platform x86_64-unknown-linux-gnu >/dev/null
cargo cyclonedx --format json --spec-version 1.5 --all-features \
  --target x86_64-unknown-linux-gnu --override-filename pegasus-ci.cdx
```

Os arquivos gerados ficam ao lado dos manifestos. As evidências do CI remoto
ficam no run correspondente ao commit. As de publicação ficam junto à versão.
