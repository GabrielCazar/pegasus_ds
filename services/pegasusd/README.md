# pegasusd

Serviço de diretório em userspace para Linux. O IPC por socket Unix autentica
cada conexão com as credenciais fornecidas pelo kernel. O armazenamento
SQLite verifica o papel e o estado do ator e confirma a auditoria na mesma
transação. O daemon usa uma conta dedicada e exige um ponto de montagem
LUKS2 com o UUID provisionado e SELinux enforcing.

- [Protocolo IPC v1](../../docs/protocols/local-ipc-v1.md)
- [Provisionamento e homologação AlmaLinux](../../deploy/almalinux/README.md)
- [ADR da fronteira de autenticação](../../docs/adr/0003-autenticacao-ipc-linux.md)

Compile com `cargo build -p pegasusd --locked`. Os testes do servidor usam
um socket Unix real e SQLite com dados sintéticos.
