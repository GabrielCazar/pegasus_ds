# pegasus-core

Camada de domínio userspace. Não implementa armazenamento, ACL, autenticação,
replicação ou auditoria ainda. Dependências e APIs de sistema devem permanecer
fora desta crate.

`Directory` mantém entradas em memória e aplica os papéis Membro, Leitor e
Administrador a cada operação. O chamador confiável fornece a identidade
autenticada e confirma o registro da decisão antes de receber o resultado.
A política é exercitada pelos testes de integração de `pegasus-ldap`.
