# Operação e recuperação do Pegasus DS

O procedimento cobre o daemon local em AlmaLinux, com SQLite em volume
LUKS2 e SELinux em enforcing. A evidência disponível vem de ensaios
sintéticos. Registre os responsáveis pela operação do serviço, custódia
do KMS, segurança e privacidade na documentação da instalação.
[Perfil de implantação](../../deploy/almalinux/README.md) ·
[Relatório e gates do ambiente](../../reports/homologacao-almalinux.md)

## Triagem e contenção

1. Abra um registro com início em UTC, instância e ambiente afetados,
   versão do daemon, sintoma, última operação confirmada e IDs de correlação
   disponíveis. Limite o acesso ao registro. Omita quadros IPC, nomes e
   atributos, chaves, credenciais e conteúdo bruto da base.
2. Confirme se `pegasusd.service` e `srv-pegasusds.mount` estão ativas.
   Em falha de início, confira o UUID do volume, o caminho de montagem,
   SELinux em enforcing, rótulos e espaço livre antes de reativar a unit.
   A unit acompanha a montagem e restringe o daemon ao socket Unix local.
3. Trate `EACCES` na conexão como recusa do host e confira rótulo, domínio
   SELinux e acesso ao grupo do socket. Para uma resposta `denied`, confira
   vínculo, estado, papel e operação. Para `unavailable`, investigue
   armazenamento e auditoria. Após perda da resposta a uma mutação,
   confronte estado e trilha antes de repetir a operação.
   [Contrato IPC](../protocols/local-ipc-v1.md)
4. Em suspeita de comprometimento ou corrupção, coordene a suspensão das
   escritas com segurança, preserve a mídia original e os registros e
   encaminhe a análise para uma cópia isolada. Em disputa sobre integridade,
   preserve a hora observada, o identificador de sequência e a correlação.
   Registre origem, custodiante, horário e digest das evidências em
   repositório restrito. Para dados pessoais, encaminhe prontamente ao
   responsável da implantação pela avaliação de impacto e da comunicação.
   [Canal oficial da ANPD](https://www.gov.br/anpd/pt-br/canais_atendimento/agente-de-tratamento/comunicado-de-incidente-de-seguranca-cis)

## Criar e verificar uma cópia

1. Registre no manifesto a revisão do daemon, versão e schema do SQLite,
   origem da cópia, instante do ponto de recuperação e versão da chave
   de proteção. Mantenha os artefatos temporários e a área de trabalho
   dentro de armazenamento cifrado e de acesso restrito.
2. Use a API de backup do SQLite para obter uma imagem consistente.
   Para migração, pare os escritores e confirme a recuperação do journal
   antes de criar a cópia. Valide o SQLite obtido e registre apenas os
   resultados da verificação e um digest do artefato cifrado.
3. Proteja a imagem inteira com um envelope autenticado e chave de dados
   exclusiva da cópia, protegida pela chave de backup do KMS. Separe
   identidades de montagem e recuperação. Marque a cópia como verificada
   após ensaiar restauração isolada e recusa de adulteração. Limpe os
   arquivos temporários conforme a política aprovada.

O laboratório demonstrou exportação consistente, recusa de adulteração e
restauração com cifragem direta pelo Transit. O formato de envelope,
a segregação operacional e o ensaio em escala seguem como gates de destino.
[ADR de criptografia](../adr/0002-criptografia-em-repouso.md) ·
[Evidência do ensaio](../../reports/homologacao-almalinux.md#resultado-do-ensaio-offline-no-naskvm)

## Restaurar e retomar

1. Identifique a falha de camada e preserve o conjunto anterior à
   intervenção. Em falha de custódia, obtenha o quórum previsto no
   ambiente e valide o KMS em isolamento. Em perda de cabeçalho LUKS2,
   recupere a cópia cifrada sob custódia e teste numa cópia isolada do
   volume. Confira o UUID esperado, desbloqueio e leitura antes da
   promoção. Em falha após queda com journal, mantenha banco e journal
   no mesmo volume e deixe o SQLite conduzir o rollback.
2. Para restaurar uma cópia da base, autentique e decifre em volume
   isolado e cifrado. Verifique a versão do schema, a compatibilidade
   do binário, `PRAGMA integrity_check` com resultado `ok` e
   `PRAGMA foreign_key_check` sem violações. Confronte o estado lógico
   esperado e a sequência de auditoria com o ponto de recuperação. Anote
   alterações posteriores para preservar eventos e reconciliar, antes da
   retomada, revogações e outras decisões de acesso aprovadas.
3. Aplique os rótulos de SELinux após a montagem e valide o candidato
   isolado com uma consulta sintética autorizada e recusas por domínio
   SELinux e UID sem vínculo. Confirme que desmontar o volume para a
   unit e retira o socket durante o ensaio. Use binário compatível com
   o schema restaurado. Após promoção, confirme a montagem, o contexto
   do processo e a consulta sintética no destino.
4. Encerre o incidente após registrar perda observada e duração de
   recuperação, pendências de reconciliação, decisão de segurança e
   responsáveis pelas correções. Referencie a evidência no relatório
   operacional com os controles de acesso correspondentes.

```mermaid
flowchart TD
    A["Falha detectada"] --> B{"Camada afetada?"}
    B -->|KMS ou cabeçalho| C["Recuperar custódia e testar o volume isolado"]
    B -->|Transação interrompida| D["Confirmar rollback com banco e journal juntos"]
    B -->|Base irrecuperável| E["Restaurar cópia autenticada em isolamento"]
    C --> F{"Integridade, autorizações e montagem válidas?"}
    D --> F
    E --> F
    F -->|Sim| G["Reconciliar revogações e retomar serviço"]
    F -->|Falha| H["Manter serviço isolado e preservar evidências"]
```

## Aceite operacional e suporte

Antes do ensaio de destino, a operação deve aprovar cobertura de suporte,
responsáveis pela escalada, versões atendidas, janela de manutenção,
frequência de teste, retenção e objetivos de serviço por perfil. Os valores
dependem da carga e das necessidades do domínio.

| Medida | Como registrar |
| --- | --- |
| Disponibilidade do diretório | Proporção de sondagens autorizadas bem-sucedidas ao IPC dentro da janela acordada. Use identidade sintética com escopo mínimo. Registre separadamente indisponibilidade e eventos de recusa. |
| Duração de backup | Tempo entre início da exportação e cópia autenticada persistida, com tamanho da base, espaço temporário e pico de memória. |
| RPO | Distância entre o início da interrupção e o último ponto recuperável confirmado. Registre lacunas na sequência e alterações pendentes de reconciliação. |
| RTO | Tempo entre o início da interrupção e o retorno de acesso autorizado após as verificações de integridade e autorização. Na homologação, registre também o tempo de execução da restauração. |
| Auditoria | Tempo do último envio confirmado, continuidade por sequência e falhas de exportação. A instrumentação de envio externo aguarda homologação. |

Repita em ambiente descartável com dados sintéticos representativos da
carga de destino. Exercite queda abrupta, recusa de artefato adulterado,
recuperação com custodiantes independentes, SELinux no destino e rollback
de migração. Registre revisões, versões, digest de artefatos, janelas
aprovadas, tempos e resultados no
[relatório de homologação](../../reports/homologacao-almalinux.md).
Para falhas no ciclo de suporte, registre severidade, alcance, evidência
mínima, responsável pelo próximo passo e prazo acordado.
[Mapa técnico de proteção de dados](../compliance/mapa-de-controles.md)
