# pegasus-ldap

Decodificador BER limitado para Bind simples, Search por presença e Unbind
LDAPv3, sem dependências externas novas nem features opcionais. Os campos
são emprestados do buffer e as requisições não expõem credenciais em
`Debug`. Consulte o [perfil de protocolo](../../docs/protocols/ldap-v3-wire.md)
para limites, fronteira de confiança e testes.

O perfil ainda precisa de schema, respostas, transporte TLS e integração
ao daemon para oferecer um serviço LDAP.
