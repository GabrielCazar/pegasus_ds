# pegasus-ldap

Codec BER limitado para Bind simples, Search por presença e Unbind
LDAPv3. Decodifica campos emprestados do buffer e codifica respostas de Bind,
entradas e conclusão de busca em buffer fixo do chamador. Requisições com
credenciais omitem `Debug`. Consulte o [perfil de protocolo](../../docs/protocols/ldap-v3-wire.md)
para limites, fronteira de confiança e testes.

O serviço LDAP depende do schema, do transporte TLS e da integração ao daemon.
