#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source env.sh
mkdir -p /workspace/deps
if [[ ! -x "$CARGO_HOME/bin/rustup" ]]; then
 curl -fsSL https://sh.rustup.rs -o /workspace/deps/rust.sh
 sh /workspace/deps/rust.sh -y --no-modify-path --profile minimal --default-toolchain 1.100.1 --target x86_64-pc-windows-gnu
fi
rustup target add x86_64-pc-windows-gnu
(
cd /workspace/deps
fetch(){
 if [[ ! -e "$1" ]]; then curl --retry 2 -fsSL "$3" -o "$1"; fi
 echo "$2  $1" | sha256sum -c
}
fetch mingw.tar.xz 7f4e94c4c3a22644d55d161c15c3c0cb4aae2373a83af87e460bb8c0af7058be https://github.com/mstorsjo/llvm-mingw/releases/download/20261215/llvm-mingw-20261215-ucrt-ubuntu-22.04-x86_64.tar.xz
if ! command -v x86_64-w64-mingw32-gcc; then tar xf mingw.tar.xz; fi
while read -r hash filename; do
 case "$filename" in
 nsis*) sub=n/nsis ;;
 gcc*) sub=g/gcc-mingw-w64 ;;
 esac
 fetch "$filename" "$hash" "https://deb.debian.org/debian/pool/main/$sub/$filename"
 dpkg-deb -x "$filename" .
done < /workspace/SenaClips/packages.sha256
)
cargo fetch --locked --target x86_64-pc-windows-gnu
cargo fetch --locked --target x86_64-unknown-linux-gnu
