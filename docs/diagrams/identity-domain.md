# Modelo de identidade do Pegasus DS

```mermaid
erDiagram
    DOMINIO ||--o{ CONTA : delimita
    DOMINIO ||--o{ GRUPO : delimita
    CONTA ||--o{ ASSOCIACAO : participa
    GRUPO ||--o{ ASSOCIACAO : recebe
    GRUPO o|--o{ CONTA : "é grupo primário POSIX de"
```

Cada associação vincula uma conta a um grupo do mesmo domínio. O grupo
primário é uma atribuição POSIX explícita da conta. Consulte o
[ADR 0007](../adr/0007-modelo-de-identidade.md) para atributos e invariantes.
