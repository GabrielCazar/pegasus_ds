# Relatório de segurança inicial

**Escopo:** revisão do scaffold e dos novos pontos de extensão; não é auditoria
nem evidência de que um servidor LDAP seguro foi entregue. O serviço ainda não
implementa rede, credenciais, persistência ou autenticação.

## STRIDE

| Risco | Exemplo | Controle requerido / estado |
|---|---|---|
| Spoofing | cliente falsifica identidade LDAP, PAM ou integração | mTLS/SASL e identidade por requisição; não implementado |
| Tampering | alteração de DIT, política ou cache | ACL, integridade transacional, validação do canal; não implementado |
| Repudiation | operação sem autoria confiável | JSON estruturado com request-id e trilha protegida; não implementado |
| Information disclosure | senha em memória/log, busca não autorizada | zeroize, TLS 1.3, ACL e minimização; não implementado |
| Denial of service | flood, parser caro, abuso de bind | limites, timeout, rate limit, backpressure e fuzz; não implementado |
| Elevation of privilege | serviço root ou IPC privilegiado | usuário dedicado, capabilities temporárias, sandbox e fail-closed; não implementado |

## Login KDE Plasma via SDDM/Linux-PAM

O fluxo está especificado em [ADR 0002](adr/0002-login-kde-sddm-pam.md). O
SDDM usa a pilha Linux-PAM do host; o Pegasus ainda não possui backend Kerberos,
resolução de identidade ou módulo PAM. Não habilitar a flag `pam_hook` nem
alterar `/etc/pam.d/sddm`: a indisponibilidade do backend deve falhar fechada e
a recuperação por conta local precisa ser demonstrada antes de qualquer
empacotamento instalável.

## Checklist de hardening

- [ ] `unsafe` limitado a fronteira aprovada e allowlist revisada.
- [ ] TLS 1.3 rustls; StartTLS/LDAPS e validação de certificados testados.
- [ ] Segredos zeroizados, KDF versionada e comparações constant-time.
- [ ] Usuário/grupo dedicados; bind privilegiado seguido de drop irreversível.
- [ ] Sandbox instalada antes de aceitar tráfego e validada por teste negativo.
- [ ] ACL determinística por entrada; autorização em todas as operações.
- [ ] Rate limit por IP/DN e mitigação de enumeração.
- [ ] Auditoria JSON sem segredos, com request-id e retenção protegida.
- [ ] Storage crash-safe, recuperação, criptografia em repouso e backup testados.
- [ ] Fuzz/property tests para parsers, ACL e formatos persistidos.
- [ ] QEMU CarlIO e interoperabilidade LDAP independente aprovados.

Até que os itens críticos acima sejam concluídos e revisados, este projeto não
deve ser exposto a uma rede nem anunciado como LDAP compatível ou seguro para
produção.
