# pegasus-sys

Fronteira `#![forbid(unsafe_code)]` e vocabulário da ABI. LinuxAbi e CarlioAbi
existem, mas ainda não executam syscalls; todas as operações reportam ausência
de suporte. Não usar esta crate para alegar compatibilidade de runtime até que
as chamadas tenham implementação e testes por host. A ABI CarlIO permanece
dependente de contrato oficial versionado.
