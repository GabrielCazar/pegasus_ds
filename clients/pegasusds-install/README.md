# pegasusds-install

O comando atual é somente um gerador de configuração para revisão:
`pegasusds-install --print-config [--integrated]`. A ativação integrada exige
detecção CarlIO por `/etc/os-release` ou `PEGASUSDS_TARGET_OS=carlio`. Não grava
em `/etc`, não cria units e não concede capabilities; esses atos aguardam os
contratos de instalação e runtime do CarlIO.
