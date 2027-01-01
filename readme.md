# Code for DM8113 project
This is the code for the DM8113 project. 
The MCMC algorithms are based on the code from https://zenodo.org/records/19508271$0 

## Usage
example command

```bash
cargo run --chain edge-switching --nr-exp 50000 --file "$file" --exp-steps 10000 --batch-size 10000 --saving 200 --burnin 5000

```
Possible to be a bit outdated use --help to see all options.

```bash
Options:
  -c, --chain <CHAIN>          [default: edge-switching] [possible values: edge-switching, global-edge-switching, curveball, global-curveball]
  -b, --burnin <BURNIN>        [default: 10000]
  -n, --nr-exp <NR_EXP>        [default: 1]
  -e, --exp-steps <EXP_STEPS>  [default: 10000]
  -s, --saving <SAVING>        [default: 100]
  -f, --file <FILE>            [default: graphs/reg_n01000_deg6.edgelist]
  -h, --help                   Print help
  -V, --version                Print version
```

`--saving` specifies how many of the first entries are saved i.e. 100 means 0-99 are saved. The last step is always
saved.