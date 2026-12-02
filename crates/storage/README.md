# pegasus-storage

Persistência SQLite local para um domínio Pegasus DS. A API pública é
`Directory`, disponível também no `pegasus-core` com a feature `sqlite`.
Requer biblioteca e headers de desenvolvimento do SQLite com suporte a
tabelas STRICT e à função `unixepoch()` (SQLite 3.38 ou superior).

O provisionador local abre o arquivo com `Directory::open` e inicializa o
primeiro operador com `bootstrap`. Um adaptador autenticado resolve o
principal para o ID persistido e chama `execute`. O daemon ainda precisa
desse adaptador para disponibilizar o diretório aos clientes.

Use dados sintéticos nos testes. Antes de operar com dados reais, aplique o
[perfil de criptografia e custódia](../../docs/adr/0002-criptografia-em-repouso.md)
e homologue a recuperação no volume de destino. O contrato de
[autorização, auditoria e migração](../../docs/adr/0001-diretorio-transacional.md)
descreve o uso e seus limites.

Execute `cargo test -p pegasus-storage --locked` para verificar persistência
após reabertura, concorrência no provisionamento, migrações e falhas de auditoria.
