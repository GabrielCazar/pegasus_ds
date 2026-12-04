#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname -- "${BASH_SOURCE[0]}")/.."

target=x86_64-unknown-linux-gnu
output_dir=target/ci-candidate
build_dir=$(mktemp -d)
trap 'rm -rf -- "$build_dir"' EXIT

pkg-config --atleast-version=3.54.0 sqlite3
sqlite_version=$(pkg-config --modversion sqlite3)
export SOURCE_DATE_EPOCH
SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)

for build in first second; do
    cargo build --locked --workspace --release --all-features \
        --target "$target" --target-dir "$build_dir/$build"
done

for executable in pegasusd pegasusds-install; do
    cmp "$build_dir/first/$target/release/$executable" \
        "$build_dir/second/$target/release/$executable"
done
printf '%s\n' 'Os dois builds produziram executáveis idênticos.'
if [[ $(pkg-config --modversion sqlite3) != "$sqlite_version" ]]; then
    printf '%s\n' 'A versão do SQLite mudou durante o build.' >&2
    exit 1
fi

lock_digest=$(sha256sum Cargo.lock)
cargo cyclonedx --format json --spec-version 1.5 --all --all-features --target "$target"
sha256sum --check <<< "$lock_digest"

mkdir -p -- "$output_dir"
install -m 0755 -- "$build_dir/first/$target/release/pegasusd" "$output_dir/"
install -m 0755 -- "$build_dir/first/$target/release/pegasusds-install" "$output_dir/"
cp -- services/pegasusd/pegasusd.cdx.json \
    clients/pegasusds-install/pegasusds-install.cdx.json "$output_dir/"

{
    printf 'commit=%s\ntarget=%s\nprofile=release\nfeatures=all\n' "$(git rev-parse HEAD)" "$target"
    if [[ -n $(git status --porcelain) ]]; then
        printf 'source_dirty=true\n'
    else
        printf 'source_dirty=false\n'
    fi
    printf '%s\n' "$lock_digest"
    rustc --version --verbose
    cargo --version
    printf 'sqlite3=%s\n' "$sqlite_version"
    cc --version
    ld --version
    cat /etc/os-release
    printf '\nFeatures resolvidas pelo Cargo\n'
    cargo tree --locked --workspace --target "$target" --all-features --edges features
    for executable in pegasusd pegasusds-install; do
        printf '\nBibliotecas dinâmicas de %s\n' "$executable"
        readelf --dynamic "$output_dir/$executable"
    done
} > "$output_dir/build-info.txt"

(
    cd "$output_dir"
    sha256sum pegasusd pegasusds-install pegasusd.cdx.json pegasusds-install.cdx.json \
        build-info.txt > SHA256SUMS
)
