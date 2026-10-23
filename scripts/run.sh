#!/bin/bash

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

#run experiments
cargo run --release -- --chain edge-switching --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000
cargo run --release -- --chain global-edge-switching --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000
cargo run --release -- --chain curveball --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000
cargo run --release -- --chain global-curveball --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000

