#!/usr/bin/env bash
set -e
rustc -O src/main.rs -o winvm
chmod +x winvm
echo "built ./winvm"
