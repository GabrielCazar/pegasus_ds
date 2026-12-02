# ADR 0002 — Criptografia em repouso e custódia de chaves

## Contexto

Identidades, atributos, associações, auditoria e cópias podem conter dados
sensíveis. O contrato do Pegasus DS exige gestão de chaves separada do
diretório. A crate de armazenamento implementa persistência e migrações.
Este ADR define o perfil de implantação a homologar.

## Decisão

No Linux, use um volume dedicado LUKS2/dm-crypt com AES-XTS para banco,
rollback journal, área temporária gravável e artefatos de recuperação locais.
O provisionador deve verificar a montagem e usar diretório privado da
identidade do serviço, permissões restritivas e política SELinux enforcing.
Backups exportados devem ser cifrados separadamente com criptografia
autenticada do provedor e chave exclusiva para backups. Dumps, swap e
temporários com dados do diretório devem permanecer protegidos pelo mesmo
perfil ou ser desativados conforme o serviço. A autorização do host e a
auditoria externa protegem contra alterações quando a base está montada.

- **Geração e uso.** Gere material independente por ambiente e volume.
  O volume tem chave de dados própria. Proteja a credencial de desbloqueio
  com uma chave de custódia versionada em HSM ou KMS equivalente. Use uma
  identidade de workload distinta, com permissão apenas para o volume
  atribuído. Entregue a credencial temporária ao provisionador por canal
  protegido. O usuário do daemon opera com o volume montado e sem acesso ao
  material de desbloqueio. Nunca grave chaves em código, banco, argumentos,
  logs ou imagens de distribuição.
- **Custódia e rotação.** Registre identificador, versão, finalidade, domínio,
  responsáveis, data de ativação e expiração no inventário de chaves.
  Separe a administração do volume da custódia e exija controle duplo para
  operações de recuperação. Defina o criptoperíodo no provisionamento.
  Rotacione credenciais com versionamento, incluindo validação do slot
  sucessor antes de revogar o anterior. Em caso de exposição da chave de
  dados, migre para volume novo com chave independente e trate os backups
  anteriores como potencialmente expostos conforme o incidente.
- **Recuperação e descarte.** Mantenha cópia cifrada do cabeçalho e registros
  de versão em custódia separada, junto com material de recuperação
  protegido por controle duplo. Teste o desbloqueio e a restauração em
  ambiente isolado. Preserve versões antigas somente enquanto houver
  backups autorizados que dependam delas. Após a expiração, elimine cópias
  de recuperação e revogue/destrua as versões conforme a política aprovada.
- **Falha fechada.** Sem desbloqueio autorizado, volume correto ou política
  de acesso aplicada, o provisionador deve impedir a inicialização do
  serviço. O caminho do banco nunca deve cair em uma montagem substituta ou
  em diretório sem criptografia.

Credenciais humanas e de serviço ficam fora do schema de atributos. O perfil
de autenticação deverá definir verificadores de senha com salt individual,
parâmetros versionados e proteção separada para material de serviço.

## Alternativas e consequências

Criptografia apenas de atributos deixaria nomes, associações e metadados do
SQLite expostos. Um backend com criptografia integrada preservaria a
proteção do arquivo durante cópias, mas acrescentaria integração
criptográfica ao serviço. O volume dedicado protege o banco e os arquivos
auxiliares enquanto bloqueado e exige proteção específica para exportações.
A implantação no CarlIO OS depende de backend de volume e gestão de chaves
que atendam às mesmas garantias.

Antes de dados reais, teste arquivo e journal em volume bloqueado, recusa
com chave indisponível, rotação, restauração de backup autenticado, revogação,
recuperação após interrupção e recusa de acesso por identidade sem permissão.
Registre as versões do host, do KMS e da política. [NIST SP 800-57 Parte 1](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final)
· [Projeto cryptsetup](https://gitlab.com/cryptsetup/cryptsetup)
