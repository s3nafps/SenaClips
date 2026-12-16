export RUSTUP_HOME=/workspace/rustup CARGO_HOME=/workspace/cargo
export PATH=$CARGO_HOME/bin:/workspace/deps/llvm-mingw-20261215-ucrt-ubuntu-22.04-x86_64/bin:$PATH
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export NSISDIR=/workspace/deps/usr/share/nsis
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-Lnative=/workspace/deps/usr/lib/gcc/x86_64-w64-mingw32/14-posix"
export XDG_CACHE_HOME=/workspace/cache
