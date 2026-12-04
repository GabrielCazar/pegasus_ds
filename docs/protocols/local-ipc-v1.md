# IPC local v1 do pegasusd

Abra um socket Unix por operação. Envie UTF-8 com campos separados por TAB,
versão inicial `1` e um LF ao final. O limite é de 1024 bytes antes do LF
e dois segundos para receber o quadro. A credencial do socket determina o
ator. IDs enviados no quadro identificam exclusivamente recursos.

| Operação | Campos após o nome da operação |
| --- | --- |
| `create_identity`, `create_group` | nome |
| `read_identity`, `read_group`, `delete_group` | ID |
| `rename_identity`, `rename_group` | ID, nome |
| `set_active` | ID da identidade, `0` ou `1` |
| `set_membership` | ID do grupo, ID da identidade, `0` ou `1` |
| `set_attribute` | ID da identidade, chave, valor |
| `remove_attribute` | ID da identidade, chave |

As chaves são `display_name` e `department`. A resposta termina em LF e
começa com versão `1`, ID de correlação hexadecimal e status. Estes são
os status e os campos subsequentes.

O daemon tem até dois segundos para enviar a resposta, contados a partir
do fim do processamento da operação. O cliente deve tratar uma resposta
sem LF final como perda de conexão antes da confirmação.

| Status | Campos |
| --- | --- |
| `ok`, `denied`, `missing`, `rejected`, `unavailable` | nenhum |
| `created` | ID persistido |
| `identity` | ID, nome, papel, ativo, pares chave/valor opcionais |
| `group` | ID, nome, IDs de membros opcionais |

Perda da conexão antes da resposta pode deixar o resultado indeterminado
para o cliente. Consulte o estado antes de repetir uma mutação.

## Escopo administrativo local

O operador ativo pode consultar identidades e grupos e administrar membros,
atributos e grupos. Um membro ativo pode consultar apenas a própria
identidade. Um vínculo UID=ID configurado pelo serviço identifica o ator
e não atribui papel. O papel e a situação ativa vêm do diretório
persistente. O protocolo não inclui execução de comandos, atribuição de
papéis nem acesso administrativo pela rede.

O daemon atribui o ID de correlação e a camada SQLite registra a operação
e o resultado sem armazenar o quadro IPC. Uma mutação depende do commit da
auditoria na mesma transação. O acesso remoto exige um contrato separado
para identidade de serviço, escopo, prazo, proteção contra replay e
publicação da trilha externa.
