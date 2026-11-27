#!/usr/bin/env bash
set -euo pipefail
umask 077

client=$(realpath -- "$(dirname -- "$0")/../pegasus-home")
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
export XDG_DATA_HOME="$scratch/local"
export REAL_RSYNC
REAL_RSYNC=$(command -v rsync)
export PEGASUS_TEST_ROOT="$scratch"
mkdir -- "$scratch/bin" "$scratch/remote"
export PATH="$scratch/bin:$PATH"

cat > "$scratch/bin/findmnt" <<'MOCK'
#!/usr/bin/env bash
case "$*" in
    *--mountpoint*)
        case "$(cat "$PEGASUS_TEST_ROOT/mount")" in
            smb) printf '%s\n' '10 cifs rw,sec=krb5,seal' ;;
            nfs) printf '%s\n' '20 nfs4 rw,sec=krb5p,xprtsec=mtls' ;;
            insecure) printf '%s\n' '10 cifs rw,sec=ntlmssp' ;;
            *) exit 1 ;;
        esac
        ;;
    *--target*) printf '%s\n' ext4 ;;
    *) exit 1 ;;
esac
MOCK
cat > "$scratch/bin/rsync" <<'MOCK'
#!/usr/bin/env bash
[[ ! -e "$PEGASUS_TEST_ROOT/fail-copy" ]] || exit 23
"$REAL_RSYNC" "$@" || exit
if [[ -e "$PEGASUS_TEST_ROOT/change-mount" ]]; then
    printf '%s\n' nfs > "$PEGASUS_TEST_ROOT/mount"
fi
MOCK
chmod +x "$scratch/bin/findmnt" "$scratch/bin/rsync"

reject() {
    if "$client" "$@" > "$scratch/output" 2>&1; then
        printf 'operação deveria ter falhado: %s\n' "$*" >&2
        exit 1
    fi
}

reject offline
printf '%s\n' insecure > "$scratch/mount"
reject sync "$scratch/remote"
printf '%s\n' smb > "$scratch/mount"
printf '%s\n' initial > "$scratch/remote/document"
ln -s -- /etc/passwd "$scratch/remote/link"
current=$("$client" sync "$scratch/remote")
[[ $(cat "$current/document") = initial ]]
[[ $(stat -c %a "$current/document") = 600 ]]
[[ ! -e "$current/link" && ! -L "$current/link" ]]
original=$(readlink "$current")

printf '%s\n' replacement > "$scratch/remote/document"
touch "$scratch/fail-copy"
reject sync "$scratch/remote"
rm -- "$scratch/fail-copy"
touch "$scratch/change-mount"
reject sync "$scratch/remote"
rm -- "$scratch/change-mount"
[[ $(readlink "$current") = "$original" ]]
[[ $(cat "$current/document") = initial ]]
shopt -s nullglob
staging=("$XDG_DATA_HOME"/pegasus-home/.staging.*)
[[ ${#staging[@]} = 0 ]]

"$client" sync "$scratch/remote" > /dev/null
[[ $(cat "$current/document") = replacement ]]
[[ $(cat "$(dirname -- "$current")/$original/document") = initial ]]
printf '%s\n' absent > "$scratch/mount"
reject sync "$scratch/remote"
[[ $("$client" offline) = "$current" ]]
printf '%s\n' 'Cópias offline e tratamento de falhas passaram.'
