# Diretórios home em rede

O servidor Linux hospeda a árvore `/srv/pegasus/homes`. Samba e NFS oferecem
o mesmo home por protocolos diferentes, usando os mesmos UID e GID POSIX.
Configure o volume criptografado, backup e auditoria antes de disponibilizar
as montagens.

## Servidor

1. Ajuste o realm, domínio e intervalo de IDs de
   [smb.conf](../../deploy/samba/smb.conf). Ingresse o servidor Samba como
   membro de um domínio AD com Kerberos. Publique IDs POSIX RFC 2307 e
   configure o NSS/Winbind e o mapeamento Kerberos do NFS para os mesmos IDs.
   Verifique a resolução de cada UID/GID e a ausência de duplicatas.
2. Provisione a raiz como `root:root`, modo `0711`. Provisione cada filho com
   o nome Unix canônico usado pelo Winbind, UID/GID do usuário e modo `0700`,
   sem ACLs herdadas que concedam acesso a terceiros. Exponha somente a
   árvore de homes. Samba exige SMB 3.1.1 cifrado, autenticação Kerberos e
   restringe o compartilhamento dinâmico ao próprio usuário.
3. Use o perfil [NFSv4](../../deploy/nfs/pegasus-homes.nfsd.conf) em host
   dedicado e ajuste a rede em [exports](../../deploy/nfs/pegasus-homes.exports).
   O exemplo usa a raiz NFSv4 `fsid=0`. Se o host já tiver uma, integre a
   exportação à topologia existente e ajuste o caminho no cliente. Instale e
   configure o serviço Kerberos NFS e o `tlshd` com certificados e CA.
   A exportação exige `krb5p`, mTLS e `root_squash`.
4. Valide com um usuário autorizado e outro usuário que tenha credenciais
   válidas, mas tente acessar um home alheio. Teste tentativas sem criptografia
   e sem Kerberos, UID/GID nos dois protocolos e revogação de conta. Restrinja
   o acesso às redes gerenciadas. Comunicação externa por SMB exige túnel
   TLS 1.3 conforme o contrato do projeto. Evite edição concorrente do mesmo
   arquivo pelos dois protocolos até validar o comportamento de locks.

Referências de configuração. [Samba smb.conf](https://www.samba.org/samba/docs/current/man-html/smb.conf.5) · [Linux exports](https://man7.org/linux/man-pages/man5/exports.5.html)

## Clientes

Em Linux, monte o compartilhamento SMB individual com
`vers=3.1.1,sec=krb5,seal` ou o home individual NFSv4 com
`vers=4.2,sec=krb5p,xprtsec=mtls`. Use o [cliente offline](../../clients/pegasus-home/README.md)
sob a identidade do usuário para guardar a cópia local. Os perfis de servidor
dependem de um provedor de identidade externo enquanto o Pegasus DS não
implementar AD/Kerberos.

A revisão CarlIO OS `03eba5958d9401991892e96a9154db00d6ee4078` ainda não
fornece montagem SMB/NFS validada. A adoção nativa depende dessa montagem, da
resolução de identidades e de testes ponta a ponta em VM. O perfil ainda
precisa de validação com um domínio e servidor NFS ativos.
