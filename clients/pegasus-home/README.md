# Pegasus Home

Cliente de referência em Bash para hosts Linux com Bash, util-linux, coreutils
e rsync. Execute como o usuário do home. Configure `XDG_DATA_HOME` em volume
local criptografado se o `HOME` estiver na rede.

```sh
pegasus-home sync /mnt/pegasus-home
cd "$(pegasus-home offline)"
```

O caminho de entrada é o ponto exato da montagem do home individual. O script
exige SMB com Kerberos e criptografia SMB ou NFS com Kerberos em modo de
privacidade e mTLS. A montagem é administrada pelo sistema ou pelo operador.
O comando offline lê a cópia local sem acessar a rede.

A sincronização copia arquivos regulares e diretórios para uma área privada
com modo `0700`. Links simbólicos, arquivos especiais e ACLs remotas ficam fora
da cópia. Cada sincronização bem-sucedida cria um snapshot completo e atualiza
`current` atomicamente. A alteração do servidor durante a cópia pode produzir
uma visão de instantes diferentes. Para consistência de aplicações, copie a
partir de um snapshot do servidor.

O comando nunca envia arquivos ao servidor. Edições offline ficam no snapshot
local em que foram feitas e precisam ser reconciliadas manualmente. Snapshots
antigos são mantidos até o usuário removê-los, por isso precisam de espaço
e retenção administrados. Usuários devem remover o cache quando o dispositivo
ou a conta forem desativados, segundo a política institucional. O armazenamento
local deve ser criptografado.

O cliente é uma referência Linux até que o CarlIO OS suporte os protocolos de
montagem e as ferramentas usadas. Consulte o [guia do servidor](../../docs/protocols/network-homes.md).
