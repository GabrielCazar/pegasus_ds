# ADR 0003 — Autenticação local do pegasusd no Linux

## Contexto

O diretório transacional recebe uma identidade verificada do transporte.
A primeira integração atende clientes no mesmo host, com contas de sistema
distintas e autorização do diretório em cada operação.

## Decisão

Use um socket Unix de stream e autentique o UID de conexão por
`SO_PEERCRED`. Use uma associação UID → ID de identidade instalada pelo
operador fora da base e da requisição. O provisionador controla a linha
de execução, as contas locais e quem atravessa o diretório do socket.
O kernel fornece a credencial e o SQLite verifica o estado atual do ator.
Clientes que delegam o descritor a outro processo delegam sua conexão.
Não reutilize um UID vinculado antes de atualizar a associação e reiniciar
o daemon. Cada conexão admite uma única operação.

O daemon gera a correlação no servidor e confirma recusas de UID não
mapeado e quadros inválidos sem gravar seu conteúdo. O socket tem acesso
restrito e timeout de leitura total. O serviço atende sequencialmente.
Quotas por cliente, auditoria externa e retenção continuam gates.

Valide o ponto de montagem, o identificador dm-crypt LUKS2, a propriedade
e as permissões. O provisionador aplica a política SELinux e controles de
ciclo de vida do volume. A verificação do daemon requer SELinux enforcing
e não substitui a validação da política do serviço.

Adote `rustix` 1.x, biblioteca mantida para interfaces Linux, licenciada
sob Apache-2.0 com exceção LLVM, Apache-2.0 ou MIT. A API segura usada pelo
daemon cobre credenciais de pares, entropia, UID efetivo e metadados do
sistema. FFI própria acrescentaria `unsafe` à fronteira. Autenticação por
senha ou certificado acrescentaria custódia e lifecycle de credenciais a
um canal local. LDAP e Kerberos têm gates próprios.

[Fluxo de autenticação e confirmação](../diagrams/autenticacao-pegasusd.md)

## Prazo de transmissão da resposta

Cada resposta tem dois segundos a partir do fim do processamento da
operação. A escrita bloqueante recebe o tempo restante antes de cada
chamada. O descarte explícito do buffer impede tentativas adicionais após
erro. Um prazo por chamada permitiria prolongar a conexão com leituras
parciais. E/S assíncrona com um prazo absoluto é uma alternativa para um
serviço que passe a atender múltiplas conexões simultâneas.

O prazo limita a entrega e preserva a transação e a auditoria já confirmadas
no diretório. Uma falha de transporte pode deixar a entrega incerta para o
cliente. [Contrato IPC](../protocols/local-ipc-v1.md)
· [Evidência do NAS](../../reports/logs/ipc-prazo-nas-20261203.log)
