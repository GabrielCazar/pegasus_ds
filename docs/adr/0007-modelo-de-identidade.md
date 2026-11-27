# ADR 0007 — Modelo de identidade do Pegasus DS

## Contexto

O protótipo mantém um domínio em memória e resolve contas pelo nome. O
backend persistente precisa preservar a identidade durante renomeações,
restauração e integração com LDAP, Kerberos e homes em rede. O
[ADR 0003](0003-autorizacao-diretorio.md) define autorização, ciclo de vida e
auditoria. O [ADR 0006](0006-dircache-posix.md) registra a projeção POSIX atual.

## Decisão

| Entidade | Identidade e vínculos |
|---|---|
| Domínio | `DomainId` imutável e nome canônico único na instância. Delimita contas, grupos, índices de nomes e vínculos. |
| Conta | `AccountId` imutável, domínio, nome canônico, papel, estado, geração de sessão e atributos tipados. |
| Grupo | `GroupId` imutável, domínio, nome canônico e atributos tipados. |
| Associação | Par único de `GroupId` e `AccountId` no mesmo domínio. O vínculo persiste se a conta ou o grupo mudar de nome. |

O Core atribui UUIDv4 com fonte criptográfica na criação. A persistência
impõe unicidade global dos UUIDs de entidades e valida o tipo e o domínio
dos vínculos. Cada identificador é definitivo após confirmação da criação.
Uma restauração preserva os IDs, as gerações e os vínculos. Uma criação
posterior sempre recebe outro ID, inclusive se usar um nome liberado.

Contas e grupos têm espaços de nomes próprios por domínio. Os nomes
canônicos de domínios, contas e grupos têm de 1 a 128 bytes e aceitam letras ASCII minúsculas, dígitos,
ponto, sublinhado e hífen, com letra ou dígito na primeira e na última
posição. O Core valida a forma canônica e aplica unicidade na mesma
transação da escrita. A entrada de um protocolo pode ter outra sintaxe.
DNs, principais Kerberos e os demais nomes externos são resolvidos para
IDs segundo o contrato de cada integração. A renomeação troca o índice de
nome atomicamente e exige provisionamento autorizado. A operação LDAP de
renomeação depende de especificação própria. O reuso de um nome após
encerramento depende da política de retenção. Sessões, auditoria e
referências persistentes usam os IDs.

### Grupos

Grupos têm membros diretos e podem ser vazios. O provisionamento de
grupos e a alteração de vínculos usam o canal administrativo confiável
do [ADR 0003](0003-autorizacao-diretorio.md), com auditoria transacional.
O papel de diretório é um campo da conta no protótipo. Em produção,
a atribuição de perfis SELinux resolve a conta pelo identificador estável
e só usa associações de grupo por mapeamento explícito. Consulte o
[ADR 0008](0008-autorizacao-selinux.md). O encerramento remove os vínculos
operacionais na mesma transação e conserva o histórico de auditoria.
A remoção de um grupo exige desvincular seus membros e tratar referências
ativas, como atribuições de grupo primário, na mesma transação.

### Atributos

| Campo | Tipo e regra |
|---|---|
| Nome canônico | Obrigatório em conta, grupo e domínio. Sintaxe e escopo de unicidade definidos acima. |
| Nome de apresentação | Texto opcional para conta ou grupo. Quando presente, UTF-8 de 1 a 256 bytes, sem caracteres de controle Unicode. O perfil LDAP interno compara literalmente o atributo de conta e permite edição conforme o ADR 0003. |
| Papel, estado e geração | Campos obrigatórios da conta, controlados pelo Core e pelo provisionamento conforme o ADR 0003. Fora do conjunto de atributos editáveis via LDAP. |
| UID e grupo primário POSIX | Projeção opcional da conta. O UID é inteiro de 32 bits e o grupo primário aponta por ID para um grupo do mesmo domínio com GID provisionado. UID e grupo primário são provisionados juntos. |
| GID POSIX | Projeção opcional do grupo, inteiro de 32 bits. Várias contas podem apontar para o mesmo grupo primário. Grupos suplementares são a projeção das associações diretas a grupos com GID. |

Na projeção POSIX, UID e GID seguem os limites do ADR 0006. UID e GID
têm índices de unicidade próprios no domínio. Quando vários domínios
compartilham um namespace numérico de propriedade de arquivos, o
mapeamento precisa impedir colisões também nesse namespace. Números
atribuídos a arquivos ou ACLs só podem ser reaproveitados após comprovar
que as referências antigas foram removidas ou migradas. O provisionamento
dos homes depende de um mapeamento POSIX consistente com Samba e NFSv4.

O esquema inicial aceita somente os campos definidos. Campos novos
exigem tipo, cardinalidade, validação, regra de comparação, política
de leitura e escrita e estratégia de migração. Credenciais pertencem
ao autenticador. A auditoria inclui IDs e códigos de motivo conforme
o ADR 0003, sem valores de atributos.

[Diagrama do modelo](../diagrams/identity-domain.md)

## Alternativas consideradas

Usar o nome ou DN como chave exigiria reescrever referências durante
renomeações e distinguir contas antigas após reuso. Usar o UID como
identidade do Core acoplaria o diretório ao namespace dos arquivos e
exigiria POSIX para todas as contas. Grupos aninhados acrescentariam
resolução transitiva, prevenção de ciclos e novas regras de autorização.

## Consequências

A implementação durável precisa introduzir IDs e índices separadamente
do protótipo. A importação de dados de diagnóstico deve detectar nomes
inválidos e conflitos antes da gravação, persistir a correspondência dos
IDs atribuídos para retomadas e resolver a tabela POSIX pelo nome antigo
durante a migração. O perfil de rede e a projeção dircache persistente
dependem desse backend.

A aceitação deve cobrir unicidade em criações concorrentes, renomeação
com vínculos intactos, reuso de nome sem herdar sessões ou vínculos,
rejeição de associações entre domínios, revogação no encerramento,
restauração com os mesmos IDs e rejeição de colisões POSIX no namespace
de arquivos compartilhado.
