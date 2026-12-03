##!/bin/bash

#if ! command -v cargo >/dev/null 2>&1; then
 # curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
 # source "$HOME/.cargo/env"
#fi

#cd DM8113_code

#run experiments
#cargo run --release -- --chain edge-switching --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000
#cargo run --release -- --chain global-edge-switching --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000
#cargo run --release -- --chain curveball --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000
#cargo run --release -- --chain global-curveball --nr-exp 10000 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000

#!/bin/bash

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  source "$HOME/.cargo/env"
fi

cd DM8113_code

FILES="graphs/n_scaling_exp/*.edgelist"

for file in $FILES
do
    echo "Running $file"
    cargo run --release -- --chain edge-switching --nr-exp 50000 --file "$file" --exp-steps 10000
    cargo run --release -- --chain global-edge-switching --nr-exp 50000 --file "$file" --exp-steps 10000
    cargo run --release -- --chain curveball --nr-exp 50000 --file "$file" --exp-steps 10000
    cargo run --release -- --chain global-curveball --nr-exp 50000 --file "$file" --exp-steps 10000

done