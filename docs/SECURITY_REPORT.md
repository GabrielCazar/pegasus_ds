# Relatório de segurança inicial

**Escopo.** O pegasusd atende IPC local Linux com credenciais de conexão do
kernel, associação UID → identidade, autorização por operação e auditoria
transacional. LDAP em rede e auditoria externa permanecem abertos.
[Diretório transacional](adr/0001-diretorio-transacional.md) ·
[Criptografia em repouso](adr/0002-criptografia-em-repouso.md) ·
[Autenticação IPC](adr/0003-autenticacao-ipc-linux.md)

## STRIDE

| Risco | Exemplo | Controle requerido / estado |
|---|---|---|
| Spoofing | cliente falsifica identidade LDAP, PAM ou integração | mTLS/SASL e identidade por requisição; não implementado |
| Tampering | alteração de DIT, política ou cache | IPC local com credencial do kernel e transações autorizadas; protocolos de rede pendentes |
| Repudiation | operação sem autoria confiável | evento local com correlação e commit atômico; exportação segregada pendente |
| Information disclosure | senha em memória/log, busca não autorizada | zeroize, TLS 1.3, ACL e minimização; não implementado |
| Denial of service | flood, parser caro, abuso de bind | quadro limitado e timeout no IPC; rate limit, backpressure e fuzz pendentes |
| Elevation of privilege | serviço root ou IPC privilegiado | daemon recusa UID root e volume inesperado; sandbox e política SELinux a homologar |

## Checklist de hardening

O CarlIO OS registrou uma prova do perfil de serviço com UID dedicado, recusa
de substituição da tabela de identidades, recusa de registro do endpoint por
cliente sem autorização e liberação do endpoint na parada. O binário veio de
uma árvore de desenvolvimento. A homologação com revisões fixadas, os limites
de recursos do serviço e os controles do LDAP permanecem em aberto.
[Validação do perfil de serviço](../../carlio-os/reports/validacao-dircache.md#validação-do-pegasusd-no-perfil-de-serviço)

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
