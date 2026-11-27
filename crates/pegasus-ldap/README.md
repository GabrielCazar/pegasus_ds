# pegasus-ldap

Fronteira prevista para LDAPv3/StartTLS/LDAPS e controles. Parser, SASL, TLS,
operações e conformidade ainda não implementados. Nenhum suporte LDAP é
declarado por esta crate.

`dispatch` encaminha operações LDAP tipadas ao diretório do Pegasus Core.
O [perfil interno](../../docs/protocols/ldap-directory.md) documenta permissões,
limites, códigos de resultado e requisitos para atendimento em rede.
