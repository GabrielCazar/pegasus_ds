# Contribuindo com Pegasus DS

Siga o [Código de Conduta](CODE_OF_CONDUCT.md). Relate problemas com
passos reproduzíveis e envie informações sensíveis aos mantenedores em privado.

## Preparação

- Leia [AGENTS.md](AGENTS.md), o [roadmap](ROADMAP.md) e, para mudanças de
  integração, o [contrato do kernel](KERNEL_CONTRACT.md).
- Use a toolchain Rust fixada no projeto e execute `cargo test --workspace --locked`.
- Documente mudanças de protocolo, segurança ou integração em ADRs e observe
  as regras de autorização para alterações na ponte de kernel.

## Revisão e evidências

- Inclua reprodução, revisão, ambiente, resultados e limitações verificadas.
  Mantenha credenciais e dados reais de diretório fora dos logs.
- Cubra autorização e protocolos com cenários positivos, negativos e de falha.
  Registre a revisão do kernel ou do FS quando a mudança consumir seus contratos.
- Siga Conventional Commits e atualize o [changelog](CHANGELOG.md).
- Consulte a [política de releases](docs/RELEASES.md) para responsáveis,
  execução da auditoria e geração do SBOM.

## Licença

GPL-3.0-only. Consulte o [arquivo LICENSE](LICENSE).
