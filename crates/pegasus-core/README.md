# pegasus-core

Camada userspace que expõe os tipos de domínio. A feature opcional `sqlite`
expõe a API local transacional de [pegasus-storage](../storage/README.md).
A feature reserva a dependência nativa aos builds que usam o backend. O
estado do daemon continua em desenvolvimento e a API pressupõe um adaptador
de autenticação confiável.

Execute `cargo test --workspace --all-features` para validar o workspace com
o backend local.
