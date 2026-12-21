#!/usr/bin/env bash
# Runs on x86_64 Linux: inside the codespace, or on your own Linux machine / WSL2. Builds Rattle once (~6.5 h on 4 cores / 16 GB), then warms the library proofs (~16 min).
# Start it in the background:  nohup bash scripts/setup.sh > ~/setup.log 2>&1 &
set -euo pipefail
cd ~
[ -d rattle ] || git clone --depth 1 https://github.com/anthropics/rattle.git
mkdir -p ~/bin
[ -x ~/bin/bazel ] || { curl -sL -o ~/bin/bazel https://github.com/bazelbuild/bazelisk/releases/download/v1.25.0/bazelisk-linux-amd64; chmod +x ~/bin/bazel; }
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
cd rattle/rattle
[ -x build/rattle ] || ./bootstrap.sh
~/bin/bazel build //tests/programs/hello/...   # checks and caches core/std proofs once
echo "RATTLE READY"
