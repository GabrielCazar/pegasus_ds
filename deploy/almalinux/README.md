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

Use SQLite 3.38 ou superior e confirme a versão usada pelo binário. A
[unit systemd](pegasusd.service) usa a conta e o grupo `pegasusds`, inicia
após `srv-pegasusds.mount`, acompanha o ciclo de vida da montagem e remove
o diretório IPC ao parar. Configure `/etc/pegasusds/pegasusd.env` com
`PEGASUS_LUKS_UUID` e `PEGASUS_UID_BINDINGS`. O segundo campo recebe uma
lista de vínculos UID=ID separados por espaço. Mantenha o arquivo sob
controle de root. O provisionador desbloqueia o volume antes da montagem
com uma identidade própria. Aplique uma política SELinux específica antes
de aceitar clientes e valide-a com identidades autorizadas e recusadas.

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

A trilha de evidências deve acompanhar a [Fase 1](../../docs/IMPLEMENTATION_PHASES.md#fase-1--domínio-de-identidade-e-armazenamento).
[Perfil de chaves e recuperação](../../docs/adr/0002-criptografia-em-repouso.md)

O KMS selecionado para o ensaio é OpenBao Transit. Use uma chave para
proteger a credencial de desbloqueio e uma segunda para os backups. Separe
permissões de montagem, restauração e administração. Para backups reais,
use um formato de envelope autenticado com chave de dados por backup, de
modo que o tamanho do banco não dependa do limite de requisição do Transit.
[OpenBao Transit](https://openbao.org/docs/secrets/transit/)
