#!/bin/bash

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  source "$HOME/.cargo/env"
fi

cd DM8113_code

FILES="graphs/1000_pwl_graphs_n1k_ple_21/*.edgelist"

for file in $FILES
do
    echo "Running $file"
    cargo run --release -- --chain global-curveball --nr-exp 10000 --file "$file" --exp-steps 10000 --saving 100 --burnin 5000 --batch-size 10000
    cargo run --release -- --chain global-edge-switching --nr-exp 10000 --file "$file" --exp-steps 10000 --saving 100 --burnin 5000 --batch-size 10000
    cargo run --release -- --chain edge-switching --nr-exp 10000 --file "$file" --exp-steps 10000 --saving 100 --burnin 5000 --batch-size 10000
done