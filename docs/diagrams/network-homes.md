# Homes em rede

```mermaid
flowchart LR
    ID["AD / Kerberos e IDs RFC 2307"]
    SMB["Samba · SMB 3.1.1"]
    NFS["NFSv4 · Kerberos e mTLS"]
    Home["Servidor · home POSIX individual"]
    Mount["Cliente · montagem individual"]
    Cache["Cliente · snapshot privado local"]
    ID --> SMB
    ID --> NFS
    SMB --> Home
    NFS --> Home
    SMB --> Mount
    NFS --> Mount
    Mount -->|"sincronização unidirecional"| Cache
```
