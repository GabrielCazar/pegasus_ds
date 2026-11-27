# pegasusd

Ponto de entrada inicial do serviço de diretório em userspace (ring 3). Ainda
não abre sockets, não persiste dados e não oferece autenticação; essas funções
dependem das fases de protocolo e segurança do roadmap.

O desenho de implantação proposto para systemd, volume ext4, TLS 1.3, Kerberos
v5 e mTLS está em [`../../docs/adr/0001-persistencia-e-autenticacao.md`](../../docs/adr/0001-persistencia-e-autenticacao.md).
A unidade em `../../deploy/systemd/pegasusd.service` é referência versionada;
nenhuma dessas opções está implementada neste binário ou instalada pelo gerador.

Execute com `cargo run -p pegasusd` após instalar a toolchain indicada na raiz.

A compilação com `--features directory-diagnostic` executa, sem argumentos,
um cenário local em memória com o Core e o adaptador LDAP tipado. O cenário
cobre consulta, alteração, exclusão, recusa anônima e falha de auditoria.
A compilação padrão sai com erro enquanto o serviço de rede estiver indisponível.

### Checkpoint local de diagnóstico

Em Unix, use o binário compilado com `directory-diagnostic`. O primeiro
comando exige um caminho novo em um diretório pai confiável e grava apenas
uma conta sintética. O segundo comando reabre e valida o checkpoint.

```sh
cargo run --locked -p pegasusd --features directory-diagnostic -- --checkpoint-diagnostic /caminho/novo
cargo run --locked -p pegasusd --features directory-diagnostic -- --verify-checkpoint /caminho/novo
```

O formato v1 preserva nomes, atributos e papéis. Sua implementação exige um
diretório privado em armazenamento confiável e um único escritor. A gravação
sincroniza o arquivo temporário antes da troca atômica e sincroniza o diretório
depois da troca. Na leitura, apenas `directory.snapshot` é considerado.
Um `directory.snapshot.next` deixado por falha bloqueia nova gravação até o
operador confirmar que não há escritor ativo e tratar esse arquivo. Um erro
na última sincronização exige reabrir o checkpoint para verificar seu estado.

A validação detecta inconsistências estruturais. O volume deve proteger os
dados contra leitura e alteração indevidas. Para produção, ainda é necessário
vincular operações e auditoria a um backend transacional, definir restauração
e retenção e testar interrupções reais no volume de destino.

## Dircache CarlIO OS

Compile com `cargo build --locked -p pegasusd --features dircache` e execute
`pegasusd --dircache /etc/pegasusds/posix-identities.tsv`. O processo faz bind em
`/run/carlio/dircache.sock`. A integração usa o protocolo v1 do kernel CarlIO OS
com base em `eb3c1bbc37e934eeceb0f540f37fdca47d139982` e requer a mudança
concomitante que preserva uma resposta já enfileirada após fechar o socket
aceito. Consulte o ADR 0006 para provisionamento e limites.
