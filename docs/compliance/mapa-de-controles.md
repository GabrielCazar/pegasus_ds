# Mapa técnico de proteção de dados e segurança

Este mapa cobre o diretório local do Pegasus DS em Linux, incluindo o IPC
v1, o banco SQLite, a auditoria e o perfil de recuperação em AlmaLinux. Ele
relaciona a implementação e os ensaios a temas de LGPD e segurança da
informação. A avaliação de aplicabilidade, o escopo do sistema de gestão,
a declaração de aplicabilidade e os prazos de retenção cabem à implantação.
[Contrato, §6.3](../../AGENTS.md#63-lgpd-e-iso-27001) ·
[Texto compilado da LGPD](https://planalto.gov.br/ccivil_03/_ato2015-2018/2018/lei/l13709compilado.htm) ·
[ISO/IEC 27001:2022](https://www.iso.org/standard/27001) ·
[Orientação ISO/IEC 27002:2022](https://www.iso.org/standard/75652.html)

## Inventário do tratamento

| Fluxo | Finalidade e dados mínimos | Acesso e evidência | Retenção, descarte e atendimento ao titular |
| --- | --- | --- | --- |
| Diretório | Identificar membros e operadores, registrar estado, grupos e associações. O perfil admite nome, nome de exibição e departamento. | O operador ativo administra os recursos autorizados. O membro ativo consulta o próprio perfil. A transação verifica o ator e o alvo. [ADR do diretório](../adr/0001-diretorio-transacional.md) | Aprovar prazos por finalidade. O IPC permite corrigir nome e atributos, remover atributos e desativar identidades. A desativação preserva o perfil e as associações. O IPC atual carece de exclusão de identidade e de fluxo completo de atendimento. |
| Autenticação local | Identificar a conexão por UID do sistema e associá-la a um ID do diretório. O vínculo fica em configuração sob controle de root. | A credencial vem do kernel. O papel e a ativação vêm do banco. A política do host e o socket delimitam clientes. [ADR da autenticação](../adr/0003-autenticacao-ipc-linux.md) · [Implantação AlmaLinux](../../deploy/almalinux/README.md) | Registrar quem aprovou cada vínculo e seu término. Remover o vínculo antes da reutilização de um UID e testar recusa após revogação. |
| Auditoria | Registrar autoria, resultado e sequência das operações. A trilha usa instante UTC, correlação, IDs e códigos de resultado. O vínculo com identidades pode identificar pessoas. | Os eventos são gravados junto às operações. Triggers protegem contra edição SQL ordinária. [ADR do diretório](../adr/0001-diretorio-transacional.md#invariantes-de-auditoria) | Aprovar prazo, acesso de investigação e descarte. A purga e o coletor segregado permanecem pendentes. |
| Backup e recuperação | Recuperar o diretório, as associações e a auditoria. A cópia mantém os dados persistidos no ponto de recuperação. | O perfil prevê LUKS2, cópia autenticada com chave separada e custódia segregada. Os ensaios usaram dados sintéticos. [ADR de criptografia](../adr/0002-criptografia-em-repouso.md) · [Homologação](../../reports/homologacao-almalinux.md) | Definir a validade das cópias e das versões de chave dependentes. Registrar descarte ou retenção excepcional. Reconciliar correções e demais decisões aprovadas após restaurar uma cópia anterior. |

## Controles, evidências e lacunas

| Tema | Referência | Evidência no projeto | Gate de implantação |
| --- | --- | --- | --- |
| Finalidade, minimização e direitos | LGPD arts. 6 e 18 | Schema com dois atributos opcionais e direitos de consulta limitados pelo papel. [IPC v1](../protocols/local-ipc-v1.md) | Aprovar finalidade de cada campo, inventário do tratamento e canal para solicitações. Verificar identidade e escopo do titular, consultar os sistemas envolvidos, executar a decisão aprovada e registrar o resultado. |
| Término e retenção | LGPD arts. 15 e 16 | Desativação, remoção de atributos e proteção da trilha local. [ADR do diretório](../adr/0001-diretorio-transacional.md) | Testar expiração e descarte para base, eventos, cópias e chaves. Formalizar retenções justificadas e como tratá-las após restauração. |
| Controle de acesso e autenticação | LGPD art. 46 e temas ISO de identidade, autenticação e privilégio | Em VM AlmaLinux, o domínio SELinux sem acesso ao socket recebeu `EACCES` com o mesmo UID do cliente autorizado. Um domínio permitido com UID sem vínculo recebeu `denied` do daemon. [Ensaio SELinux](../../reports/homologacao-almalinux.md#ensaios-de-recuperação-em-vm-descartável) | Reexecutar os testes na instalação de destino e revisar periodicamente contas, vínculos e acessos administrativos. |
| Criptografia, backup e continuidade | LGPD art. 46 e temas ISO de criptografia e recuperação | Ensaios sintéticos cobriram recusa com chave indisponível, rotação, recusa de cópia adulterada e rollback após queda da VM. [Homologação](../../reports/homologacao-almalinux.md) | Demonstrar recuperação com custodiantes independentes, cópia cifrada do cabeçalho sob custódia e backup autenticado com chave de dados por cópia na escala de destino. |
| Registros, monitoramento e incidentes | LGPD arts. 37, 46 e 48 e temas ISO de eventos e resposta | Eventos locais por operação e procedimento inicial de resposta. A trilha descreve operações do serviço. O registro organizacional das atividades de tratamento deve abranger também processos externos ao daemon. [ADR do diretório](../adr/0001-diretorio-transacional.md#invariantes-de-auditoria) · [Guia operacional](../operations/operacao-e-recuperacao.md) | Aprovar retenção, homologar um coletor independente com detecção de falhas e exercitar resposta, avaliação de impacto e comunicação pelo controlador. [Canal oficial da ANPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/comunicado-de-incidente-de-seguranca-cis) |

Para cada revisão, registre a versão do produto, o ambiente de evidência,
o responsável do controle, o resultado do ensaio e a lacuna residual.
Referencie evidências sintéticas no repositório. Mantenha registros de casos
reais, identificadores de pessoas e material de recuperação em repositório
operacional com acesso controlado.
