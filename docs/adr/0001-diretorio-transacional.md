# ADR 0001 — Diretório transacional, autorização e auditoria

## Contexto

A prova em memória não preserva identidade e auditoria após reinício. A fase 1
precisa de um domínio local recuperável que possa receber adaptadores de
autenticação em fases posteriores.

## Decisão

Use SQLite por domínio, em armazenamento local, com IDs inteiros positivos
atribuídos pelo banco. A referência externa futura deve incluir domínio, tipo
e ID. Identidades e grupos têm espaços de IDs e nomes independentes. Nomes
aceitam de 1 a 64 caracteres ASCII e são normalizados para minúsculas. Renomear
preserva o ID. Desativar preserva o perfil e as associações, e reativar retoma
essas associações. Grupos planos têm associação direta única e a exclusão do
grupo remove suas associações na mesma operação. Os atributos iniciais são
`display_name` e `department`, com até 256 bytes de UTF-8 por valor e sem
caracteres de controle. Credenciais ficam fora desse modelo.

| Ator | Consulta de identidade | Consulta de grupo | Alterações |
| --- | --- | --- | --- |
| Operador ativo | Qualquer identidade | Qualquer grupo | Membros, grupos, atributos e associações |
| Membro ativo | Próprio perfil | Recusada | Recusadas |
| Ator ausente, desconhecido ou inativo | Recusada | Recusada | Recusadas |

O provisionador local cria um único operador em base vazia. A API normal
protege a identidade do operador e cria apenas membros. Grupos e atributos
jamais conferem privilégio. O transporte deve autenticar o principal,
vinculá-lo ao ID do domínio correto e gerar o identificador de correlação.
A transação relê o papel e a ativação e avalia a operação e o alvo. A API local
confia nesse adaptador e ainda não está exposta pelo daemon. Não há delegação
ou autorização offline neste perfil.

### Invariantes de auditoria

1. Uma leitura ou escrita só é confirmada ao chamador após o commit do seu
   próprio evento. Falha de auditoria reverte a mutação e impede entregar leituras.
2. Recusas e conflitos esperados recebem eventos próprios quando o banco
   está disponível. Indisponibilidade do banco gera erro fechado. O serviço
   deverá encaminhar esse erro como métrica e alerta por canal independente,
   sem dados de perfil.
3. Cada evento contém sequência, UTC do host, correlação, ator conhecido
   quando presente, operação, IDs dos alvos, resultado e motivo enumerado.
   O domínio é o da base e o ator efetivo coincide com o autenticado.
   O bootstrap usa motivo explícito de provisionamento local.
4. Nomes, atributos, credenciais, chaves e SQL bruto ficam fora da trilha.
   Correlação agrupa eventos, sem conferência de replay. A sequência ordena
   eventos mesmo com ajuste de relógio. A implantação deve monitorar a hora.
5. Triggers bloqueiam atualização e exclusão por SQL ordinário. A identidade
   do serviço e a política do host protegem banco e journal. A trilha local
   não prova integridade contra administrador do host ou alteração offline.
   Antes da produção, exporte para coletor segregado com proteção contra
   alteração e alerte sobre falta de espaço e falhas de exportação. O
   responsável pelo domínio deve aprovar a retenção e testar a expiração
   antes de receber dados reais. O protótipo não implementa purga.

### Migração e recuperação

Use `BEGIN IMMEDIATE` para serializar escritores, incluindo a decisão de
autorização e a inserção do evento. Use chaves estrangeiras, rollback journal
em modo DELETE e sincronização EXTRA. A abertura verifica `application_id` e
aplica as migrações numeradas em uma transação junto com `user_version`.
Bases de outro aplicativo e versões mais novas são recusadas. A migração
001 cria o diretório e a 002 introduz a auditoria para operações futuras,
sem fabricar histórico anterior.

Para atualizar uma implantação, pare os escritores, confirme a recuperação
do journal, tire uma cópia consistente cifrada e valide sua restauração em
isolamento. Depois da migração, verifique a versão, use `integrity_check` e
`foreign_key_check` e teste a consulta de um perfil sintético. Para voltar,
pare o serviço e restaure a cópia anterior junto com seu binário compatível.
Eventos posteriores à cópia devem ser preservados conforme a política de
incidentes. Caso o commit dê erro e o resultado seja incerto, consulte a
trilha por correlação antes de repetir uma operação administrativa.

## Alternativas e consequências

PostgreSQL adicionaria um serviço e um canal de rede ao perfil inicial.
Persistência própria exigiria implementar recuperação, locking e migração.
SQLite reduz o escopo operacional, serializa escritores e depende das
garantias de locking e sincronização do volume. O alvo CarlIO OS/Pegasus FS
exige prova dessas garantias antes de receber esta base. A integração atual
usa o SQLite do host. O binding rusqlite tem licença MIT e releases upstream
ativos. A fronteira FFI fica no driver externo e a crate local proíbe
`unsafe`. A dependência adiciona a biblioteca nativa e seus riscos de
manutenção ao build. [Releases rusqlite](https://github.com/rusqlite/rusqlite/releases)
· [Atomicidade SQLite](https://www.sqlite.org/atomiccommit.html)
· [Garantias de sincronização](https://sqlite.org/pragma.html#pragma_synchronous)
