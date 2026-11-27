# ADR 0001: persistência em ext4 e autenticação

- **Estado:** proposta para implementação
- **Data:** 2026-11-18
- **Seções do contrato:** AGENTS.md 2, 3, 5, 6, 7, 8 e 10

## Contexto

O Pegasus DS ainda não implementa armazenamento ou autenticação. O serviço
precisa de persistência transacional recuperável e canais de rede autenticados,
sem confundir filesystem com criptografia ou declarar suporte prematuro a
protocolos.

## Decisão proposta

- O diretório de dados do serviço será `/var/lib/pegasusds`, em volume dedicado
  formatado em ext4 e montado pelo sistema operacional. O Core acessará arquivos
  somente por APIs userspace; não implementará parsing/manipulação de ext4.
- systemd será o gerenciador base do serviço no Linux: unidade versionada,
  usuário/grupo dedicados, início condicionado à montagem dos caminhos de estado,
  reinício controlado e sandbox do processo. A unidade de referência fica em
  `deploy/systemd/pegasusd.service` e ainda não é instalada pelo gerador atual.
- Usar PostgreSQL como backend transacional inicial, com arquivos de dados no
  volume ext4. A seleção final depende de benchmark, revisão de dependências,
  operação/backup e ADR de esquema antes da implementação.
- Para dados sensíveis em repouso, usar volume protegido por LUKS2 ou gestão de
  chaves equivalente, com chave fora do volume e procedimento de rotação e
  recuperação. ext4 não fornece criptografia por si só. Credenciais de usuário
  serão derivadas com KDF apropriada e parâmetros versionados; nunca texto plano.
- Restringir o diretório ao usuário/grupo dedicado do serviço (modo `0750` para
  diretório e permissões mais restritas nos arquivos), sem execução privilegiada
  pelo Core. Backup e restauração devem preservar ACLs, propriedade, criptografia
  e consistência do banco; não copiar arquivos ativos sem snapshot consistente.
- LDAP e API externa só aceitarão TLS 1.3 com validação de certificados. Para
  autenticação de usuário, Kerberos v5 é o protocolo corporativo alvo; LDAP SASL
  GSSAPI pode ser adotado após especificar escopo e interoperabilidade. Bind
  simples só poderá ocorrer dentro de TLS e com derivação/verificação segura de
  senha. Replicação entre nós usará mTLS e identidades de serviço distintas.
- Toda operação sensível terá autorização por ação/recurso, limites e auditoria
  sem segredos. Falhas de identidade, política, certificado ou armazenamento
  devem falhar fechadas.

## Contrato do adaptador transacional

`Directory::execute_transaction` avalia a operação sobre a revisão carregada,
prepara o estado resultante de mutações aceitas e entrega esse estado com o
evento de auditoria a um único callback. A revisão deve ser conferida dentro
da transação, inclusive para leituras e decisões negadas. O adaptador confirma
o callback apenas depois do commit durável. Se a confirmação se perder,
suspende o atendimento pela instância, recupera a revisão do banco e usa o
registro durável da requisição para decidir se a operação já foi aplicada.

O snapshot entregue ao callback serve para testar a fronteira do Core. O
esquema de produção, o controle de revisão, o tratamento durável de
duplicatas e a conexão com o `pegasusd` continuam pendentes. Os testes do Core
simulam sucesso e falha do commit. A homologação do backend deve provocar
interrupções antes e após o commit e restaurar um backup no volume de destino,
comprovando que a revisão recuperada e a auditoria correspondem.

## Configuração de implantação de referência

Preparar o dispositivo e a chave LUKS é responsabilidade do operador, conforme
política de gestão de chaves e recuperação do ambiente. Depois de montar o
volume ext4 em `/var/lib/pegasusds`, verificar `findmnt -T
/var/lib/pegasusds` e garantir que o filesystem reportado seja `ext4`. O serviço
deve recusar inicialização se o caminho não estiver no volume esperado ou se as
permissões estiverem incorretas. Opções de montagem devem ser validadas para a
distribuição; `nodev,nosuid,noexec` são recomendadas quando compatíveis com a
operação do banco.

A unidade systemd usa `RequiresMountsFor=/var/lib/pegasusds` para ordenar o
início após a montagem necessária. Essa diretiva não verifica o tipo ext4 nem
desbloqueia LUKS; isso deve ser provido pela configuração de montagem e
criptografia do host e validado pelo futuro serviço. O diretório do PostgreSQL,
se selecionado, precisa de unidade e política de montagem próprias.

Exemplo de configuração lógica (chaves ainda não consumidas pelo binário):

```toml
[storage]
backend = "postgresql"
data_dir = "/var/lib/pegasusds"
require_ext4 = true
require_encrypted_block_device = true
sync = "durable"

[authentication]
minimum_tls_version = "1.3"
user_protocol = "kerberos-v5"
ldap_sasl_mechanism = "gssapi"
replication = "mtls"
fail_closed = true
```

Este bloco é especificação de implantação, não configuração já suportada pelo
`pegasusd`. Não colocar senhas, chaves privadas ou keytabs neste TOML, em argv ou
logs; usar mecanismo de segredos do sistema operacional. A unidade de referência
inicia o binário sem argumentos até que um contrato de configuração seja
implementado.

A unidade de referência também é um artefato de implantação, ainda não
instalado pelo `pegasusds-install`; validar caminhos e diretivas no host alvo
antes de habilitar o serviço.

## Consequências e validações requeridas

PostgreSQL oferece transações e recuperação, mas adiciona serviço e dependência
operacional; deverá ser avaliado quanto a licença, manutenção, segurança e
backup antes de adicioná-lo ao workspace. ext4 dá semântica de filesystem, mas
não substitui criptografia de bloco. TLS 1.3 protege transporte; Kerberos v5 e
GSSAPI seguem não implementados. Antes de declarar pronto: validar montagem e
permissões, falha por filesystem incorreto, crash recovery, backup/restauração,
rotação/recuperação de chaves, testes negativos de TLS/Kerberos, replay,
autorização e auditoria.

## Alternativas consideradas

- SQLite sobre ext4: menor operação, mas concorrência, replicação e evolução
  multi-nó precisariam de decisão própria; não selecionado para o primeiro
  desenho corporativo.
- ext4 sem criptografia de bloco: rejeitado para dados sensíveis, pois ext4 não
  cifra o conteúdo.
- Apenas senha sobre conexão sem TLS: rejeitado por expor credenciais e sessão.
