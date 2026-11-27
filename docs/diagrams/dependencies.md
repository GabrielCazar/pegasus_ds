# Dependências da base ao lançamento

Os pré-requisitos abaixo derivam do roadmap e dos ADRs 0001 e 0002. A árvore efetiva do workspace Cargo aparece no [painel](../../progress/html/index.html).

```mermaid
flowchart TD
    Base["Fundação · Rust, contratos, CI e auditoria"] --> Domain["Domínio · identidades, autorização e auditoria"]
    Domain --> Storage["Persistência · migrações, recuperação e gestão de chaves"]
    Storage --> LDAP["LDAP v3 e API · TLS 1.3 e conformidade"]
    LDAP --> Auth["Kerberos v5, GSSAPI, DNS/SRV e NTP"]
    Auth --> Admin["Administração e agente CarlIO em userspace"]
    Auth --> PAM["Integração SDDM/PAM · autorização de conta e recuperação"]
    Auth --> Replication["Replicação · mTLS, conflitos e testes de caos"]
    Storage --> Replication
    Admin --> SMB["Avaliação de SMB 3.x isolado"]
    Admin --> Bridge["Ponte opcional · ABI verificada e aprovação humana"]
    CarlIO["CarlIO OS · isolamento CPL3, ABI Linux, VFS e rede"] --> Agent["Validação do agente e do workload em VM"]
    Admin --> Agent
    Agent --> Release
    CarlIO --> Bridge
    Admin --> Release["Lançamento · E2E, SBOM, proveniência e operação"]
    Replication --> Release
    PAM -. "se incluído no escopo" .-> Release
    SMB -. "se incluído no escopo" .-> Release
    Bridge -. "se incluída no escopo" .-> Release
```

PostgreSQL e LUKS2 constam como opções no ADR 0001. A seleção de componentes
externos e suas versões depende de validação técnica, segurança e licenças.
