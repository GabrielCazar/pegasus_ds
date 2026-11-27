# Domínio IdM e estação Plasma no AlmaLinux 9

O perfil de produção do Pegasus DS exige SELinux em modo enforcing e a
política validada conforme o [ADR 0008](../../docs/adr/0008-autorizacao-selinux.md).
A instalação FreeIPA deste guia não instala o módulo do Pegasus DS.

Use duas VMs AlmaLinux 9 com atualizações vigentes, nomes permanentes,
resolução DNS direta e reversa, sincronização de horário e console local
de recuperação. O servidor roda FreeIPA, 389 Directory Server, Kerberos,
DNS integrado e CA. A estação roda Plasma/SDDM e usa a integração IdM
da distribuição por SSSD, NSS e PAM.

| Papel | Exemplo |
|---|---|
| Domínio DNS e realm | `idm.example.com` e `IDM.EXAMPLE.COM` |
| Servidor | `ipa.idm.example.com` |
| Estação | `plasma01.idm.example.com` |

## Instalação

No servidor, execute como root:

```sh
./install-idm server idm.example.com ipa.idm.example.com
```

No instalador interativo, selecione os encaminhadores DNS da organização.
Forneça as credenciais pelos prompts. Configure as regras de firewall para IdM
e DNS na zona da rede gerenciada conforme a documentação da distribuição.
Aponte a estação para o DNS do domínio e valide os registros LDAP e Kerberos
SRV antes de ingressar. No cliente, execute como root:

```sh
./install-idm plasma idm.example.com ipa.idm.example.com
```

A estação usa validação do ticket pelo keytab local e autenticação online,
com cache de credenciais desativado. O home local é criado na primeira
sessão. Para homes em rede, configure o armazenamento como etapa própria.
O perfil Samba ADS existente exige AD e não ingressa diretamente em um
realm IdM como se fosse AD. Mantenha AD/IdM em domínios separados quando
adotar uma relação de confiança. [Homes em rede](../../docs/protocols/network-homes.md)

## Acesso e autenticação aprimorada

No IdM, use grupos de usuários e de hosts para limitar o acesso ao Plasma.
Exemplo para um domínio de laboratório, com um TGT administrativo ativo:

```sh
ipa group-add plasma-users --desc 'Usuários autorizados no Plasma'
ipa group-add-member plasma-users --users=usuario-teste
ipa hostgroup-add plasma-workstations --desc 'Estações Plasma gerenciadas'
ipa hostgroup-add-member plasma-workstations --hosts=plasma01.idm.example.com
ipa hbacsvc-add sddm
ipa hbacrule-add plasma-login
ipa hbacrule-add-user plasma-login --groups=plasma-users
ipa hbacrule-add-host plasma-login --hostgroups=plasma-workstations
ipa hbacrule-add-service plasma-login --hbacsvcs=sddm
ipa hbactest --user=usuario-teste --host=plasma01.idm.example.com --service=sddm --rules=plasma-login
```

Se `sddm` já existir, reutilize o serviço. Confira os serviços PAM usados
pelo SDDM e pela abertura de sessão na versão instalada, inclusive
`systemd-user`. Reproduza as regras necessárias para acesso administrativo
e outros serviços antes de desabilitar a regra global `allow_all`.
Com console local disponível e autologin desabilitado, inicie o SDDM
temporariamente com `systemctl start sddm`. Teste login permitido, login negado
e recuperação por conta local antes de habilitar o SDDM no boot.

Para cada usuário piloto, registre um token de uso único no portal IdM sob
canal protegido. Confirme que o token do usuário funciona e aplique
`ipa user-mod usuario-teste --user-auth-type=otp`. Teste senha sozinha,
OTP incorreto e senha mais OTP no KDC e no SDDM. Use a política de senha e
bloqueio por grupo do IdM. Mantenha um operador e uma conta local de recuperação
fora da mudança piloto. Guarde QR codes e sementes OTP fora de logs e tickets
de suporte. [Autenticação IdM](https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/9/epub/accessing_identity_management_services/introduction-to-the-ipa-command-line-utilities_accessing-idm-services)

## Validação e recuperação

Na estação ingressada, rode como usuário comum:

```sh
./check-idm ipa.idm.example.com IDM.EXAMPLE.COM dc=idm,dc=example,dc=com usuario-teste
```

A verificação exige a CA do ingresso, valida o certificado por nome em
TLS 1.3, obtém TGT e ticket LDAP em cache temporário, consulta o diretório
via SASL GSSAPI e confirma a resolução NSS. No servidor, verifique também
`ipa-healthcheck --failures-only`. Conseguir negociar TLS 1.3 prova suporte
do endpoint. Antes de exposição externa, valide que as políticas de TLS de
cada serviço rejeitam versões anteriores onde o contrato exigir TLS 1.3.

Em falha do cliente, use o console e a conta local para parar o SDDM, corrigir
ou remover o arquivo `/etc/sssd/conf.d/90-pegasus-idm.conf` e recuperar o
ingresso. Use `ipa-client-install --uninstall` para desfazer um ingresso de
teste. Configure réplica, backups IdM, restauração e renovação de certificados
antes de uso em produção.

A implantação usa os serviços FreeIPA do AlmaLinux. A API LDAP interna do
Pegasus DS, o daemon Rust e a integração nativa CarlIO OS continuam com seu
ciclo de implementação separado.

[Repositórios e Plasma no AlmaLinux](https://wiki.almalinux.org/documentation/after-installation-guide.html#desktop-environment) · [Instalação IdM](https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/9/html-single/installing_identity_management/index)
