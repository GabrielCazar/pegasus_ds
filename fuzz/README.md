# Fuzzing do Pegasus DS

O alvo `ldap_wire` exercita `decode`, `frame_len` e `read_frame` com os
mesmos bytes. Valida o tamanho e o consumo de cada quadro aceito, além de
percorrer os atributos das buscas decodificadas. O corpus contém requisições
LDAP sintéticas de Bind vazio, Search da raiz e Unbind, quadros consecutivos
e comprimentos BER recusados. O alvo usa memória local, sem sockets,
identidades, chaves ou arquivos de produção.

## Executar

Em um host Linux com compilador C++, instale o nightly de testes e o
subcomando usado pela campanha.

```sh
rustup toolchain install nightly-2026-11-14 --profile minimal
cargo +nightly-2026-11-14 install cargo-fuzz --locked --version 0.13.2
cargo +nightly-2026-11-14 fetch --locked --manifest-path fuzz/Cargo.toml
```

Na raiz do repositório, passe uma cópia do corpus para manter os insumos
versionados separados das mutações geradas durante a campanha.

```sh
scratch_corpus=$(mktemp -d)
cp fuzz/corpus/ldap_wire/* "$scratch_corpus"
CARGO_NET_OFFLINE=true cargo +nightly-2026-11-14 fuzz run ldap_wire "$scratch_corpus" -- -runs=10000 -max_len=32768 -timeout=5
```

Para sessões mais longas, mantenha um corpus de trabalho e substitua o limite
de iterações por um prazo de execução apropriado com `-max_total_time`.
A [campanha no CI](../.github/workflows/fuzz.yml) impõe ambos os limites.

## Dependência de teste

`libfuzzer-sys` integra o runtime LLVM libFuzzer ao harness Rust e é mantido
pelo projeto [Rust Fuzz](https://github.com/rust-fuzz/libfuzzer). A versão
`0.4.13` declara `(MIT OR Apache-2.0) AND NCSA` no manifesto. Alguns
arquivos C++ distribuídos trazem `Apache-2.0 WITH LLVM-exception` no
cabeçalho, com referência aos [termos do LLVM](https://llvm.org/LICENSE.txt).
O workspace de fuzzing é isolado e não é publicado.
Produção usa outro workspace e outro lockfile, sem dependência no runtime
do harness. O aceite desta dependência exige registro da aprovação de
licença pelo mantenedor, conforme o §5.3 do contrato do Pegasus DS.

Uma suíte determinística cobre regressões conhecidas. A instrumentação do
libFuzzer complementa a suíte com mutações orientadas por cobertura e
validação contínua dos parsers BER.
