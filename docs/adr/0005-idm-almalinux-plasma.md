# ADR 0005 — IdM externo para estações Plasma

## Contexto

As estações Linux precisam de identidade, autenticação e política corporativas
enquanto o Core Pegasus ainda desenvolve seus próprios endpoints. O ADR 0002
continua aplicável à futura integração PAM nativa.

## Decisão

Usar FreeIPA em servidor AlmaLinux 9 e ingressar estações Plasma separadas
com as ferramentas IdM existentes. SSSD valida tickets e aplica HBAC pela
pilha PAM da distribuição. O perfil usa autenticação de domínio online.
Autenticação multifator é ativada primeiro para contas piloto depois do
registro de tokens. Consulte o [perfil de implantação](../../deploy/almalinux/README.md).

## Alternativas e consequências

Um módulo PAM próprio depende de backend e testes de segurança ainda
pendentes. Manter o servidor de diretório separado da estação reduz serviços
e credenciais de infraestrutura presentes no desktop. A implantação precisa
validar acesso e recuperação local, sincronização de tempo, TLS e DNS antes
do uso. Cache offline de arquivos e login offline são políticas independentes.
Aplicam-se as seções 2, 3, 6, 7 e 8 do contrato.
