# Pegasus DS em AlmaLinux

Monte o sistema de arquivos de um volume dedicado LUKS2 na raiz de um caminho
absoluto e canônico. Use modo `0700` e a conta dedicada do daemon como
proprietária. Mantenha o diretório IPC separado, controlado pelo serviço, em
modo `0750` com grupo dos clientes. O daemon cria o socket em modo `0660`
com o grupo efetivo do processo. Use UIDs locais dedicados para clientes e
para o serviço. Provisionamento e montagem pertencem ao administrador.

Execute os comandos abaixo com a identidade do serviço. Use no segundo
comando o ID retornado pelo bootstrap e o UID do cliente operador. O
bootstrap é uma operação única, com daemon parado.

```sh
pegasusd bootstrap /srv/pegasusds UUID-LUKS2 operador
pegasusd serve /srv/pegasusds UUID-LUKS2 /run/pegasusds/directory.sock UID=ID
```

Use SQLite 3.54.0 ou superior e confirme a versão usada pelo binário. A
[unit systemd](pegasusd.service) usa a conta e o grupo `pegasusds`, inicia
após `srv-pegasusds.mount`, acompanha o ciclo de vida da montagem e remove
o diretório IPC ao parar. Configure `/etc/pegasusds/pegasusd.env` com
`PEGASUS_LUKS_UUID` e `PEGASUS_UID_BINDINGS`. O segundo campo recebe uma
lista de vínculos UID=ID separados por espaço. Mantenha o arquivo sob
controle de root. O provisionador desbloqueia o volume antes da montagem
com uma identidade própria.

## Política SELinux do daemon

Compile o módulo com o pacote `selinux-policy-devel` do AlmaLinux, no
diretório [selinux](selinux/).

```sh
make -f /usr/share/selinux/devel/Makefile pegasusd.pp
sudo semodule -i pegasusd.pp
sudo restorecon /usr/local/bin/pegasusd
sudo restorecon -R /srv/pegasusds
```

Aplique o rótulo do volume **depois** da montagem. A unit exige a
transição para `pegasusd_t`. Verifique também o rótulo de
`/run/pegasusds` após o systemd criar o diretório. O módulo declara
`/var/run/pegasusds` porque esse é o caminho canônico na política
SELinux do AlmaLinux. Ao compilar a política do cliente autorizado,
disponibilize `pegasusd.if` em
`/usr/share/selinux/devel/include/services/` e use
`pegasusd_stream_connect` no domínio cliente.
O cliente precisa ainda de acesso ao grupo do socket, de um vínculo UID=ID
e de autorização para a operação. Valide a recusa SELinux com dois
domínios confinados sob o mesmo UID autorizado. Valide separadamente
a recusa do daemon com um domínio permitido e UID ausente dos vínculos.
Pare a montagem e confirme a parada da unit e a remoção do socket.

## Evidências da homologação

Use VM isolada e um overlay descartável do QCOW2 de 20 GiB do NAS. Registre
revisão, digest da imagem convidada, versões de kernel, cryptsetup, SQLite,
SELinux e provedor de chaves. Use apenas dados sintéticos. A matriz de
aceitação é composta pelos seguintes ensaios.

- Recusar o daemon com ponto de montagem ausente, UUID incorreto e política
  SELinux fora do estado exigido.
- Validar abertura com credencial atual, inclusão de credencial sucessora,
  reabertura com a sucessora e falha após revogação da anterior.
- Validar recuperação de desmontagem/interrupção com journal no mesmo volume
  e integridade SQLite. Conferir os IDs e eventos anteriores à falha.
- Exportar backup consistente com SQLite, cifrá-lo e autenticar sua integridade
  com chave independente do volume. Restaurar em ambiente isolado, rejeitar
  backup adulterado e comparar integridade e conteúdo lógico.
- Exercitar custódia, rotação e recuperação com o provedor de destino e
  controle duplo, sem registrar material secreto nos logs.

A trilha de evidências acompanha a [Fase 1](../../docs/IMPLEMENTATION_PHASES.md#fase-1--domínio-de-identidade-e-armazenamento).
[Ensaio em VM descartável e gates de destino](../../reports/homologacao-almalinux.md)
[Perfil de chaves e recuperação](../../docs/adr/0002-criptografia-em-repouso.md)

O KMS selecionado para o ensaio é OpenBao Transit. Use uma chave para
proteger a credencial de desbloqueio e uma segunda para os backups. Separe
permissões de montagem, restauração e administração. Para backups reais,
use um formato de envelope autenticado com chave de dados por backup, de
modo que o tamanho do banco não dependa do limite de requisição do Transit.
[OpenBao Transit](https://openbao.org/docs/secrets/transit/)

Os [ensaios de recuperação](lab/) usam credenciais e dados sintéticos em
uma VM isolada. O script de cabeçalho gera sua própria imagem, perde
as cópias dos metadados e os keyslots, restaura e confere UUID e dados.
O ensaio de queda usa duas inicializações do mesmo par de QCOW2. Após
`prepare` emitir `VM_CRASH_READY` na serial, interrompa o processo QEMU
com SIGKILL e inicie `verify` com os mesmos discos. A chave de teste tem
64 bytes aleatórios e fica em uma mídia temporária dedicada e privada,
compartilhada pelas duas inicializações.
