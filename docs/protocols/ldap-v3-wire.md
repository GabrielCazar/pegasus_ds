# Perfil inicial do codec LDAPv3

O perfil segue a estrutura de mensagens e a codificação BER da
[RFC 4511](https://www.rfc-editor.org/rfc/rfc4511.html), §§4 e 5.1.
A entrada de `pegasus_ldap::decode` é um único quadro integral.
O transporte pode usar `pegasus_ldap::frame_len` para obter o tamanho
do primeiro quadro assim que receber seu cabeçalho, antes de ler o corpo.

| Operação | Campos aceitos |
| --- | --- |
| Bind | Versão 3, DN UTF-8 e credencial simples como bytes opacos |
| Unbind | Conteúdo vazio |
| Search | DN base UTF-8, os três escopos padrão, `neverDerefAliases`, limites de tamanho e tempo, `typesOnly`, filtro de presença e seleção de atributos |

O quadro tem limite de 16 KiB, incluindo o cabeçalho. A busca aceita até
32 atributos. O decodificador aceita comprimento BER definido e rejeita
truncamento, bytes excedentes, identificadores de mensagem inválidos,
controles, SASL e operações ou filtros fora do perfil. A validação dos
atributos é estrutural. O schema e a normalização de DNs pertencem à
camada de diretório.

## Respostas

`pegasus_ldap::encode_response` escreve um quadro em um buffer reutilizável
de 16 KiB fornecido pelo chamador e devolve a fatia que deve ser transmitida.
Bind devolve `BindResponse`. Search devolve zero ou mais mensagens
`SearchResultEntry` seguidas de um `SearchResultDone`. Unbind encerra a
sessão sem resposta. Todas as respostas da operação devem carregar o
identificador positivo da requisição.

As respostas de resultado usam DN correspondente e diagnóstico vazios.
Cada entrada aceita até 32 atributos, com valores binários e conjunto de
valores vazio para `typesOnly`. A camada de diretório seleciona e autoriza
atributos e valores antes de chamar o codec. Ela deve aplicar os limites
de tempo e quantidade da busca, independentemente do limite por quadro.

## Fronteira de confiança

O decodificador empresta campos do buffer recebido. As requisições que
podem conter credenciais não implementam `Debug`. O daemon mantém o
transporte local existente. Antes de ativar um listener LDAP, é preciso
integrar TLS 1.3, autenticação e autorização por operação e limites de
sessão e de consulta. A sessão deve descartar a identidade anterior ao
receber um novo Bind e só estabelecer a identidade se a autenticação
for bem-sucedida.

## Verificação

`cargo test -p pegasus-ldap --locked --offline` exercita os três tipos
de requisição, truncamentos, limites e opções recusadas. Os testes de
resposta comparam vetores BER e verificam o limite exato do quadro,
atributos, valores binários e IDs. O [alvo cargo-fuzz](../../fuzz/README.md)
cobre o decodificador e o enquadramento BER com um corpus sintético.
Conformidade de sessão, interoperabilidade com clientes independentes
e execução contínua da campanha são gates da fase 2.

## Enquadramento da sessão

`pegasus_ldap::read_frame` lê um quadro de um fluxo já protegido e usa
um buffer de 16 KiB fornecido pela sessão. Rejeita comprimento excessivo
antes de ler o corpo, distingue EOF entre quadros de truncamento e preserva
os bytes do próximo quadro. A sessão deve impor um prazo para o quadro
inteiro, encerrar a conexão em falha de enquadramento e limitar a vida do
buffer que contém credenciais.
