# Fluxo IPC do pegasusd

```mermaid
flowchart TD
    A["Conexão Unix"] --> B{"UID do kernel tem vínculo?"}
    B -- Não --> C["Registrar recusa, sem ler o quadro"]
    B -- Sim --> D{"Quadro v1 válido?"}
    D -- Não --> E["Registrar quadro inválido"]
    D -- Sim --> F{"Ator ativo e operação autorizada?"}
    F -- Não --> G["Registrar recusa de política"]
    F -- Sim --> H["Executar operação e registrar resultado na mesma transação"]
    C --> I{"Auditoria confirmada?"}
    E --> I
    G --> I
    H --> I
    I -- Sim --> J["Enviar resposta com ID de correlação"]
    I -- Não --> K["Responder indisponível"]
```
