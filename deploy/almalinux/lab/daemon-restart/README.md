# Reabertura do diretório pelo daemon após reboot

Execute a fixture somente em uma VM AlmaLinux 9 descartável e sem rede.
Use um overlay novo para o sistema e um disco VirtIO vazio de 1 GiB para
o volume de prova. O roteiro formata o disco de dados da VM em LUKS2.
A chave descartável fica no disco do sistema para permitir o desbloqueio
após reboot. O ensaio cobre a camada de armazenamento, a política SELinux,
a autenticação e a persistência dos dados. A custódia externa tem ensaio próprio.

Monte uma ISO NoCloud com rótulo `cidata`. Inclua os arquivos desta pasta,
exceto este README, e o executável `client` compilado de `client.c` com
`cc -static -Wall -Wextra -Werror`. Inclua o binário `pegasusd`, a unit
`pegasusd.service`, os arquivos `pegasusd.te`, `pegasusd.fc` e
`pegasusd.if` do perfil AlmaLinux. Inclua `libsqlite3.so.0` compatível
com o piso exigido pelo daemon e pela glibc do convidado. Forneça
`cryptsetup.rpm` e, em `rpms/`, os RPMs assinados de desenvolvimento
da política SELinux e suas dependências. O convidado verifica as assinaturas.

A console serial deve registrar `PASS_DAEMON_COMMIT`,
`PASS_SELINUX_DENIAL_SAME_UID`, `PASS_DAEMON_DENIAL_OTHER_UID`,
`PEGASUS_FIRST_BOOT_EXIT=0`, `PASS_DAEMON_REOPEN_AUTHENTICATED_AFTER_REBOOT`
e `PEGASUS_SECOND_BOOT_EXIT=0`. A primeira inicialização cria o grupo
`rebootprobe` via socket Unix. A segunda abre o volume, inicia a unit e
consulta o mesmo grupo com o cliente autenticado após o reboot da VM.
