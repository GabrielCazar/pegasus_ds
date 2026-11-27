# ADR 0004 — Homes em rede e cópia offline

## Contexto

Os arquivos do home precisam estar disponíveis na rede e localmente durante
uma desconexão. Servidor e cliente precisam manter o isolamento das
identidades e evitar alterações remotas acidentais após falhas de rede.

## Decisão

Usar Samba e NFSv4 como serviços separados do Core, com armazenamento POSIX
comum, Kerberos e mapeamento de identidades comum. Publicar cópias locais
por snapshot em userspace, sob a conta do usuário, após uma sincronização
concluída. Os perfis e requisitos estão no
[guia de rede](../protocols/network-homes.md). Aplicam-se as seções 2, 3, 6, 7
e 8 do contrato técnico.

## Alternativas consideradas

Montar diretamente sobre o home local deixa a sessão dependente da rede.
Sincronização bidirecional exige resolução de conflitos e controle de versão
do servidor para preservar as alterações concorrentes. Implementar SMB e NFS
no Core ampliaria a superfície de protocolo e aproximaria a operação sobre
arquivos do serviço de identidade.

## Consequências

O servidor é a origem da cópia. A edição offline permanece local até
reconciliação. O servidor e o cliente devem proteger cópias em repouso e
definir retenção e revogação. A integração nativa no CarlIO OS requer
montagens e identidade validadas para os dois protocolos.
