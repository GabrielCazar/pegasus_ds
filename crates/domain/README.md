# pegasus-domain

Regras puras de identidades. A crate valida IDs, nomes de diretório e
atributos de perfil e avalia a política local baseada em papel, estado e
operação. Preserva `AccountName` para os consumidores existentes.
O transporte deve autenticar o ator e o armazenamento deve verificar seu
estado persistido antes de aplicar a política.

Execute `cargo test -p pegasus-domain` para validar as regras de entrada.
