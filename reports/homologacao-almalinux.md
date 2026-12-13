# Validação do perfil AlmaLinux em VM descartável

Ensaio de 02/12/2026. QEMU/TCG x86-64 com modelo de CPU `max`, dois
vCPUs, 3 GiB de RAM, rede externa desativada, overlay do sistema e disco
VirtIO de dados QCOW2 novo de 20 GiB. O NAS foi consultado e a imagem
oficial foi usada como base local. A primeira tentativa com o modelo de
CPU padrão parou no init por falta de x86-64-v2.

| Artefato | SHA-256 |
| --- | --- |
| AlmaLinux 9 GenericCloud x86_64 | `8d1aefbea25472d141055c2aa0a9da383fae2a948d676de8a689b47f74c1ee5b` |
| OpenBao 2.7.0 linux amd64 | `c3ab5de9e778223445487ccbfb16c291bf491642b688f3a3df5aeba23d9b3667` |
| pegasusd, release local sobre `594f0ae1a226b6a7ac8c3e891ba71052a9cfd5b6` | `7ceb4c1082e128eeea28e064057aa78f0e5b262792e99eb8e091a626cadbe2d8` |

O manifesto AlmaLinux foi validado pela assinatura da chave oficial
`BF18AC2876178908D6E71267D36CB86CB86B3716` e pelo SHA-256 do artefato.
O OpenBao foi conferido contra o manifesto da release.
[AlmaLinux Generic Cloud](https://wiki.almalinux.org/cloud/Generic-cloud.html)
· [OpenBao 2.7.0](https://github.com/openbao/openbao/releases/tag/v2.7.0)

O OpenBao foi preparado em modo de desenvolvimento, restrito ao loopback
da VM isolada. Credenciais sintéticas foram geradas no convidado e
mantidas em `/run`. O modo de desenvolvimento permite testar operações e
permissões do Transit, mas a custódia persistente, o controle duplo e a
recuperação do próprio KMS exigem o provedor de destino.

## Resultado parcial no NAS/KVM

A VM AlmaLinux 9.9 iniciou em SELinux enforcing. Os RPMs oficiais do
cryptsetup 2.8.6 e e2fsprogs passaram na verificação de assinatura no
convidado. O OpenBao 2.7.0 ativou Transit e criou as chaves de volume e
backup. O roteiro saiu com código 1 antes de confirmar a separação de
permissões do token e antes de formatar o disco LUKS2.

A imagem forneceu SQLite 3.34.1. O perfil Pegasus DS requer SQLite 3.38
ou superior para as migrações. A próxima execução precisa fornecer
uma versão compatível e confirmar o escopo do token, a abertura e a
rotação LUKS2, a política SELinux específica e a recuperação transacional.
[Saída serial selecionada](logs/almalinux-kvm-20261202.log)

## Resultado do ensaio offline no NAS/KVM

A nova VM usou dois vCPUs, 2 GiB de RAM, rede desativada, um overlay novo
da imagem verificada e um QCOW2 descartável de 20 GiB. O RPM de
`cryptsetup` passou na verificação de assinatura no convidado. O daemon e
o teste Python usaram SQLite 3.50.2 de `libsqlite3-sys 0.35.0` em um
diretório de bibliotecas dedicado à VM. O pacote SQLite 3.34.1 do sistema
foi preservado.

| Gate | Evidência no NAS/KVM |
| --- | --- |
| OpenBao Transit | A credencial de montagem decifrou o envelope de desbloqueio e recebeu HTTP 403 ao tentar decifrar um envelope válido da chave de backup. A decifragem falhou depois de parar o OpenBao. |
| SELinux e montagem | O bootstrap recusou caminho desmontado, UUID incorreto e SELinux em permissive. Com o UUID correto, o volume montado e SELinux em enforcing, a conta dedicada inicializou o diretório. |
| Rotação LUKS2 | O teste rotacionou a chave Transit, validou o slot sucessor antes da revogação, confirmou a recusa da credencial antiga e reabriu o volume com a nova. |
| Recuperação SQLite | Após `SIGKILL` durante uma transação com rollback journal, o SQLite recuperou o banco no mesmo volume. A verificação de integridade e o hash do conteúdo lógico coincidiram com o estado anterior. |
| Backup | A API de backup do SQLite gerou uma cópia consistente. O Transit usou a chave de backup para cifrar a cópia e recusou adulteração. A restauração preservou a integridade e o conteúdo lógico. |

O roteiro terminou com `PASS_LAB` e `PEGASUS_LAB_EXIT=0`.
[Versões, digest da mídia e marcadores da serial](logs/almalinux-kvm-offline-20261202.log)

## Ensaios de recuperação em VM descartável

| Gate | Observação |
| --- | --- |
| Cabeçalho LUKS2 | Em AlmaLinux 9.9 no NAS/KVM, o ensaio apagou os metadados e keyslots de uma imagem sintética. A abertura falhou. Após restaurar o cabeçalho, o UUID coincidiu e a reabertura em leitura devolveu os bytes gravados. A integração com a cópia cifrada em custódia separada permanece pendente. |
| Queda da VM inteira | O hipervisor recebeu SIGKILL durante uma transação com journal persistido. A VM reiniciou com os mesmos QCOW2, reabriu o LUKS2 e recuperou o SQLite. A verificação confirmou a linha com commit, a ausência das linhas da transação interrompida, a integridade do banco e a remoção do journal. A carga foi uma tabela sintética de teste. |
| OpenBao persistente | O OpenBao 2.7.0 com Raft de nó único passou no NAS/KVM pelo reinício selado e no host pela restauração de uma cópia offline do Raft, com o armazenamento original fora do caminho ativo. Uma parte Shamir, inclusive quando reapresentada, manteve o Transit indisponível. Duas partes distintas permitiram decifrar o envelope anterior com a mesma credencial restrita. O ensaio automatizado simulou os dois custodiantes na memória de um processo. |
| Unit e SELinux | A política compilou e carregou em AlmaLinux 9.9. A auditoria da primeira execução identificou a recusa de escrita no diretório IPC rotulado como `var_run_t`. A regra passou a usar o caminho canônico `/var/run/pegasusds`. Na VM do NAS em enforcing, a unit executou em `pegasusd_t`; o diretório e o socket receberam `pegasusd_runtime_t`. O cliente autorizado consultou a identidade. Um domínio sem autorização SELinux recebeu `EACCES` sob o mesmo UID. Um cliente no domínio permitido, mas com UID sem vínculo, recebeu `denied` do daemon. [Evidência SELinux](logs/almalinux-selinux-20261202.log) |
| Backup na escala de destino | O ensaio anterior cobriu uma base sintética pequena e cifragem direta pelo Transit. Falta o fluxo de envelope autenticado com chave por backup e o perfil de carga do destino. Registre tamanho e composição da base, duração de exportação e recuperação, pico de memória e disco, recusa de adulteração e integridade lógica após restauração. |


A faixa informada para a capacidade dos servidores de dados e de diretório
é de 128 GiB a 16 TiB. Para dimensionar o ensaio, registre por perfil a
capacidade do servidor, o volume efetivamente ocupado pelos dados e o
tamanho da base SQLite do Pegasus DS, incluindo identidades, grupos,
atributos e auditoria. Defina, antes de cada ensaio de aceite, duas janelas
máximas para o perfil, uma para backup e outra para restauração, conforme o
volume a processar e a necessidade operacional do serviço. Registre as
janelas e os tempos medidos junto às evidências. A restauração termina
quando a integridade dos dados e a disponibilidade do serviço forem
verificadas.

Para o ensaio em escala real, reserve espaço para a carga ativa, a cópia
cifrada e o destino da restauração, além dos arquivos temporários do método
de backup. O levantamento do laboratório encontrou 1,3 GiB livres em
`/tmp` no NAS. Esse espaço serve para os ensaios sintéticos pequenos. O
perfil real ainda precisa de uma área descartável dimensionada e das
janelas de aceite da carga escolhida.

No KVM local, a execução completa confirmou também que parar
`srv-pegasusds.mount` deixa a unit inativa e remove o diretório e o socket
IPC. O cliente permitido foi compilado usando a interface publicada
`pegasusd_stream_connect`.

A homologação de destino segue aberta. Repita a validação da unit e
dos rótulos SELinux em enforcing na instalação de destino, incluindo a
recusa de clientes e a parada quando o volume for desmontado. O ensaio de
custódia requer duas identidades operacionais independentes e validação da restauração da
cópia com o perfil do OpenBao de destino. O ensaio de cabeçalho requer a
cópia cifrada sob a custódia prevista no ADR. A evidência da queda cobre a
recuperação do SQLite no volume LUKS2 da VM.
[Marcadores dos ensaios de recuperação](logs/almalinux-recuperacao-20261202.log)

## Regressão do IPC em 03/12/2026

O daemon compilado com o prazo total de resposta do IPC foi exercitado
no NAS com QEMU/KVM em BIOS e UEFI, com overlay e disco VirtIO de dados
novos para cada firmware, 2 GiB de RAM, dois vCPUs e rede desativada.
Nas duas execuções, a unit subiu no domínio SELinux dedicado em enforcing,
o cliente autorizado consultou sua identidade, clientes fora da política
ou sem UID vinculado foram recusados e desmontar o volume parou a unit e
removeu o socket. O teste de prazo expirado foi executado no host.

No QEMU local, as tentativas TCG em BIOS e UEFI atingiram o prazo durante
o boot. A repetição KVM em BIOS chegou ao estágio final do cloud-init,
mas atingiu o prazo sem registrar os marcadores do roteiro. O gate local
da regressão permanece pendente.

[Hashes e marcadores do NAS](logs/ipc-prazo-nas-20261203.log) ·
[Tentativas locais](logs/ipc-prazo-local-20261203.log)

## Reabertura pelo daemon após reboot

Em QEMU/KVM local com AlmaLinux 9.9, BIOS e UEFI, o daemon da revisão
`8399a0b` abriu um volume LUKS2 montado sob SELinux enforcing. Um cliente
autenticado por credencial do socket Unix criou o grupo `rebootprobe`.
O daemon recusou um UID sem vínculo e o SELinux recusou um domínio sem
permissão usando o mesmo UID. Desmontar o volume parou a unit. A VM
reiniciou, reabriu o volume, subiu a unit no domínio `pegasusd_t` e o
cliente autenticado consultou o grupo gravado. Cada firmware usou
discos descartáveis próprios. Os dois boots de cada ensaio saíram com
status zero.

A fixture usa SQLite 3.54.1 e mantém a chave descartável no disco de
sistema da VM para o segundo boot. A custódia externa fica em um ensaio
separado. A fixture inicial esperava preservar a grafia mista do nome.
A versão final compara o nome canônico e passou nos dois firmwares.

- [Fixture](../deploy/almalinux/lab/daemon-restart/README.md) · [Hashes](logs/daemon-reabertura-artefatos.log) · [26 testes host](logs/daemon-reabertura-host.log)
- [BIOS local](logs/daemon-reabertura-alma-bios.log) · [UEFI local](logs/daemon-reabertura-alma-uefi.log)
- NAS cabeado, QEMU/KVM em BIOS e UEFI. Em 04/12, a fixture final passou
  após a recuperação do espaço em `/tmp`. A ISO e a base AlmaLinux
  tiveram hashes iguais na estação e no NAS. Os dois boots em cada
  firmware saíram com status zero, com montagem LUKS2, SELinux enforcing,
  recusas por domínio e UID e consulta autenticada ao grupo após reboot.
  [Resumo e hashes](logs/daemon-reabertura-nas-20261205-014245.txt) ·
  [BIOS](logs/daemon-reabertura-nas-20261205-014245-bios.log) ·
  [UEFI](logs/daemon-reabertura-nas-20261205-014245-uefi.log)
