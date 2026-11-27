# ADR 0003 — Autorização de entradas do diretório

## Contexto

O Core e o adaptador LDAP precisam aplicar a mesma política. O diretório
volátil atende ao desenvolvimento do contrato em userspace enquanto o backend
persistente e a autenticação do ADR 0001 estão em desenvolvimento.

## Decisão

A matriz abaixo descreve o protótipo e serve de referência para a
política SELinux de produção definida no [ADR 0008](0008-autorizacao-selinux.md).

O protótipo define papéis fixos. O Core avalia o papel vigente, a ação e a
entrada alvo a cada requisição. O adaptador de entrada é responsável por
autenticar o ator e vinculá-lo ao domínio antes de chamar o Core. Ausência de
identidade válida, domínio divergente ou ação fora da matriz resulta em recusa
antes de revelar existência, atributos ou estado da entrada alvo.

| Papel | Ler e comparar | Criar | Alterar | Remover |
| --- | --- | --- | --- | --- |
| Membro | Própria entrada | Vedado | Vedado | Vedado |
| Leitor | Entradas do domínio | Vedado | Vedado | Vedado |
| Administrador | Entradas do domínio | Cria membro | Atributo de apresentação | Somente membro |

Comparações seguem a mesma política de leitura. O canal local confiável
provisiona papéis e inicializa o primeiro administrador. Para produção, esse
canal deve autenticar e autorizar o operador, registrar o papel anterior e o
novo e preservar pelo menos um administrador ativo. A interface LDAP segue
a matriz e os limites descritos no [contrato LDAP](../protocols/ldap-directory.md).

### Ciclo de vida para produção

| Transição | Condição e efeito |
| --- | --- |
| Ausente → provisionada | Administrador autorizado cria a entrada como membro, com nome canônico único no domínio e identificador imutável próprio. |
| Provisionada → ativa | Canal confiável confirma o vínculo com a credencial. Só contas ativas iniciam sessões e atuam no diretório. |
| Ativa → suspensa | Canal confiável revoga sessões e impede novos acessos. A entrada e seu histórico permanecem disponíveis a leitores autorizados. |
| Suspensa → ativa | Canal confiável revalida o vínculo com a credencial. O acesso exige nova autenticação. |
| Provisionada, ativa ou suspensa → encerrada | O encerramento revoga o acesso e conserva um registro com o identificador para correlação e retenção. Contas privilegiadas exigem remoção do papel pelo canal local antes do encerramento. |

Encerramento é terminal. Se o nome for reutilizado, a nova conta recebe outro
identificador. O autenticador valida domínio, identificador, estado e geração
de credencial ou sessão a cada requisição. Suspensão, encerramento, rotação de
credenciais e mudança de papel invalidam sessões anteriores. A geração muda
na mesma transação que altera a política ou a credencial. Após esse commit,
uma avaliação baseada na revisão anterior deve ser refeita antes de produzir
efeito ou liberar dados.

### Invariantes de auditoria

- Registre decisões permitidas e negadas, incluindo leituras e comparações,
  além de bootstrap, provisionamento, transições e revogações. Identifique o
  domínio, o solicitante autenticado quando disponível, o ator efetivo, a ação,
  o alvo, o resultado, a revisão avaliada, a correlação e o instante de fonte
  confiável. Use identificadores estáveis e códigos de motivo controlados.
- Exclua credenciais, tokens, valores de atributos e dados pessoais
  desnecessários. Restrinja leitura da trilha, impeça alteração ou exclusão
  pelo operador comum e aplique retenção e descarte documentados.
- Confirme auditoria durável antes de responder com os dados ou o resultado
  da decisão. Grave a mutação aceita, a auditoria e o registro de
  idempotência na mesma transação, conferindo a revisão avaliada conforme o
  [contrato do adaptador transacional](0001-persistencia-e-autenticacao.md#contrato-do-adaptador-transacional).
  Falha de auditoria bloqueia a resposta normal e a publicação local.
- Em confirmação perdida, suspenda o atendimento pela instância até recuperar
  a revisão e o resultado durável. Uma repetição com a mesma chave no escopo
  do domínio e do ator, para a mesma operação, nunca reaplica a mutação.
  Reutilizar a chave para outra operação gera conflito. A recuperação de
  resultados preserva a autorização vigente antes de expor dados.

## Alternativas consideradas

Duplicar a política no LDAP e na API interna criaria decisões divergentes.
ACLs arbitrárias e grupos aninhados exigiriam um modelo de precedência e um
mecanismo de persistência e revogação que ainda precisam ser definidos.

## Consequências

O protótipo cobre um domínio em memória, identifica entradas pelo nome
canônico e implementa a matriz e a confirmação da decisão por callback.
`execute_transaction` prepara a mutação junto com o evento para entrega ao
adaptador. O backend durável, os identificadores imutáveis, as transições,
a invalidação de sessões e a trilha protegida são requisitos de produção
pendentes. As APIs locais de bootstrap e provisionamento precisarão integrar
a mesma fronteira de auditoria.

### Gates de aceitação

- Exercitar cada célula da matriz, inclusive leitura e comparação da própria
  entrada, alvo inexistente sem autorização, ator ausente, outro domínio e
  tentativa de remover uma conta privilegiada.
- Exercitar cada transição, sessões antigas após mudanças de papel ou
  suspensão, reuso do nome com novo identificador e concorrência entre
  revogação e operação autorizada na revisão anterior.
- Injetar falha da auditoria em leitura, recusa e mutação. Verificar ausência
  de dados expostos e ausência de alteração local. Interromper o backend
  antes e depois do commit, restaurar a revisão e repetir a mesma requisição
  para provar consistência e ausência de efeitos duplicados.
- Verificar que a trilha cobre operações do canal local, exclui dados
  sensíveis e exige autorização própria para consulta.
