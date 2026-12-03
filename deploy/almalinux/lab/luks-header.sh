#!/usr/bin/env bash
set -euo pipefail
umask 077

# A imagem gerada aqui é o único alvo de escrita do ensaio.
work=$(mktemp -d /run/pegasus-header.XXXXXXXX)
mapping="pegasus-header-${work##*.}"
cleanup() {
    if [[ -b "/dev/mapper/$mapping" ]]; then
        cryptsetup close "$mapping"
    fi
    rm -rf -- "$work"
}
trap cleanup EXIT
cd "$work"

truncate -s 64M volume.img
openssl rand -out unlock.key 64
openssl rand -out payload 4096
cryptsetup luksFormat --batch-mode --type luks2 --key-file unlock.key volume.img
uuid=$(cryptsetup luksUUID volume.img)
cryptsetup open --key-file unlock.key volume.img "$mapping"
dd if=payload of="/dev/mapper/$mapping" bs=4096 count=1 conv=fsync status=none
cryptsetup close "$mapping"
cryptsetup luksHeaderBackup --header-backup-file header.img volume.img

# Apaga as duas cópias de metadados e os keyslots até o limite do backup.
dd if=/dev/zero of=volume.img bs=4096 count="$(stat -c %s header.img)" \
    iflag=count_bytes conv=notrunc,fsync status=none
if cryptsetup isLuks volume.img ||
    cryptsetup open --test-passphrase --key-file unlock.key volume.img >/dev/null 2>&1; then
    exit 1
fi
echo PASS_LUKS_HEADER_LOST
cryptsetup luksHeaderRestore --batch-mode --header-backup-file header.img volume.img
test "$(cryptsetup luksUUID volume.img)" = "$uuid"
cryptsetup open --readonly --key-file unlock.key volume.img "$mapping"
dd if="/dev/mapper/$mapping" of=restored bs=4096 count=1 status=none
cmp payload restored
cryptsetup close "$mapping"
echo PASS_LUKS_HEADER_RESTORED
