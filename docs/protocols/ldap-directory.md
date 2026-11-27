# Perfil interno de LDAP e diretório

O adaptador recebe uma operação tipada, uma identidade autenticada fornecida
por código confiável e um único alvo já resolvido. Cada instância do diretório
atende um domínio. O valor do atributo de apresentação aceita UTF-8 de 1 a
256 bytes sem caracteres de controle. Compare usa igualdade literal.

| Papel | Search base e Compare | Add e Modify | Delete |
|---|---|---|---|
| Membro | Própria entrada | Recusado | Recusado |
| Leitor | Qualquer entrada | Recusado | Recusado |
| Administrador | Qualquer entrada | Cria membro e edita nome de apresentação | Exclui membros |
| Anônimo ou identidade ausente | Recusado | Recusado | Recusado |

A autorização antecede a consulta da existência do alvo. Recusas retornam
`insufficientAccessRights` (50). Alvo ausente após autorização retorna
`noSuchObject` (32). Criação duplicada retorna `entryAlreadyExists` (68).
Atributo inválido retorna `invalidAttributeSyntax` (21). Se o registro de
auditoria falhar, o adaptador retorna `unavailable` (52). A comparação devolve
um booleano interno para a futura codificação como `compareFalse` ou
`compareTrue`. [RFC 4511, seção 4.1.9](https://www.rfc-editor.org/rfc/rfc4511.html#section-4.1.9)

O [ADR 0007](../adr/0007-modelo-de-identidade.md) define os IDs persistentes,
os grupos e o esquema de atributos do Core.

A API atual opera dentro do processo. Ativação em rede depende de parser
BER com limites, resolução e normalização de DN, schema de rede, controles
LDAP, autenticação de sessão, TLS 1.3 e testes de interoperabilidade e fuzzing.
O `pegasusd` ainda não abre portas.
