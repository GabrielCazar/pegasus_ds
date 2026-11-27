# ADR 0006 — Resolução POSIX em userspace para o dircache

O CarlioOS separa o broker AF_UNIX SOCK_SEQPACKET da fonte de identidades.
Como o Core ainda não persiste UID e GID, o modo opt-in `pegasusd --dircache`
carrega uma tabela POSIX explícita e local. Cada linha contém nome, UID e GID
separados por tabulação. Provisione o arquivo e seu diretório com escrita
exclusiva do administrador e revise conflitos com identidades locais.
O serviço recusa UIDs duplicados, nomes duplicados e IDs inferiores a 1000
ou iguais a 4294967295. Um grupo primário pode ser compartilhado.

O processo carrega até 1 MiB antes de registrar o socket, valida os frames
v1 de até 1024 bytes e devolve o ticket original. O serviço oferece uma
consulta por conexão e TTL zero. Reinicie o processo para aplicar mudanças
na tabela. Erro de configuração impede o bind e frame malformado encerra a
conexão. O usuário do socket pode resolver identidades POSIX da tabela,
de acordo com a política de conexão implementada pelo sistema que hospeda
o socket. Restrinja o acesso ao endpoint em instalações Linux de teste.

Usamos rustix 1.1.4 para evitar FFI própria e preservar a semântica de pacote,
que o UnixStream não oferece. A crate mantida no ecossistema Bytecode Alliance
publica licença MIT como opção e tem API tipada para descritores, sockets
e poll. A feature é opcional. O conjunto Linux efetivamente compilado
inclui bitflags e linux-raw-sys, ambos com opção MIT. Consulte
[documentação da API net](https://docs.rs/rustix/1.1.4/rustix/net/).

Derivar IDs por hash criaria colisões e atribuições implícitas de identidade.
A alternativa futura é provisionar atributos POSIX no backend transacional
e associar a resolução ao mesmo estado autorizado do diretório. O ELF
assinado e a política de registro do kernel continuam necessários no CarlioOS.
A aprovação em Linux usa um par de sockets SEQPACKET. A execução no kernel
CarlioOS com a imagem aprovada e a ligação ao NSS têm homologação própria.
