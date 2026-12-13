# Fluxo de autorização do diretório

```mermaid
flowchart TD
    Request["Contexto autenticado e operação"] --> Begin["Abrir transação e reler ator"]
    Begin --> Policy{"Ator ativo e operação permitida?"}
    Policy -->|Sim| Apply["Consultar ou alterar"]
    Policy -->|Não| Denied["Preparar evento de recusa"]
    Apply --> Event["Registrar resultado"]
    Denied --> Event
    Event --> Commit{"Evento e transação confirmados?"}
    Commit -->|Sim| Reply["Entregar resultado ou recusa"]
    Commit -->|Não| Stop["Reverter quando aplicável e retornar erro de armazenamento"]
```
