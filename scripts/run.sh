#!/bin/bash

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  source "$HOME/.cargo/env"
fi

cd DM8113_code

export CARGO_TARGET_DIR="$PWD/target_run2"
BIN="$CARGO_TARGET_DIR/release/MCMC"

FILES="graphs/n_scaling_exp/*.edgelist"
FILES=$(ls $FILES | sort -V)

cargo build --release || exit 1

for file in $FILES
do
    echo "Running $file"
    "$BIN" --chain edge-switching --nr-exp 50000 --file "$file" --exp-steps 10000 --batch-size 10000 --saving 200 --burnin 5000
    "$BIN" --chain global-edge-switching --nr-exp 50000 --file "$file" --exp-steps 10000 --batch-size 10000 --saving 200 --burnin 5000
    "$BIN" --chain curveball --nr-exp 50000 --file "$file" --exp-steps 10000 --batch-size 10000 --saving 400 --burnin 5000
    "$BIN" --chain global-curveball --nr-exp 50000 --file "$file" --exp-steps 10000 --batch-size 10000 --saving 400 --burnin 5000
done