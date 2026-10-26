# Usage

example command

```bash
cargo run --release -- --chain global-curveball --nr-exp 1 --file graphs/pwl_n10000_ple2.1_mindeg1.edgelist --exp-steps 10000 --burnin 10000
```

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