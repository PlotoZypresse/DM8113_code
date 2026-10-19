use crate::chains::randomizer::{Randomizer, RandomizerBuilder};
pub use crate::graph::*;
use itertools::Itertools;
use rand::prelude::SliceRandom;
use rand::{Rng, RngExt};

#[derive(Clone)]
pub struct Curveball {
    adjacency_list: Vec<Vec<Node>>,
    trades: Vec<(Node, Node)>,
    global: bool,
    trader: Trader,
    update_buffer: Vec<EdgeUpdate>,
}

impl RandomizerBuilder for Curveball {
    fn new_from(num_nodes: Node, edges: Vec<Edge>) -> Self {
        let adjacency_list = adjvec_from_edgelist(num_nodes, edges.clone());
        Self::new(adjacency_list)
    }
}

impl Curveball {
    pub fn new(adjacency_list: Vec<Vec<Node>>) -> Self {
        let n = adjacency_list.len();
        Self {
            adjacency_list,
            trades: Vec::with_capacity(n / 2),
            global: false,
            trader: Trader::new(n as Node),
            update_buffer: Vec::with_capacity(n),
        }
    }

    pub fn enable_global_trades(&mut self) {
        self.global = true;
        self.trades.clear();
    }

    fn populate_non_global_trades(&mut self, rng: &mut impl Rng) {
        let n = self.adjacency_list.len() as Node;
        while 2 * self.trades.len() < n as usize {
            let u = rng.random_range(0..n);
            let v = rng.random_range(0..n);
            if u == v {
                continue;
            }
            self.trades.push((u, v));
        }
    }

    fn populate_global_trades(&mut self, rng: &mut impl Rng) {
        let mut permutation = (0..self.adjacency_list.len() as Node).collect::<Vec<_>>();
        permutation.shuffle(rng);

        self.trades.clear();
        self.trades
            .extend(permutation.iter().copied().tuples::<(Node, Node)>());
    }

    pub fn populate_trades(&mut self, rng: &mut impl Rng) -> usize {
        if self.global {
            self.populate_global_trades(rng);
        } else {
            self.populate_non_global_trades(rng);
        }
        self.trades.len()
    }
}

impl Randomizer for Curveball {
    fn num_nodes(&self) -> Node {
        self.adjacency_list.len() as Node
    }

    fn randomizer_step(&mut self, rng: &mut impl Rng) -> u64 {
        if self.trades.is_empty() {
            self.populate_trades(rng);
        }

        let (u, v) = self.trades.pop().unwrap();

        let (u, v) =
            if self.adjacency_list[u as usize].len() <= self.adjacency_list[v as usize].len() {
                (u, v)
            } else {
                (v, u)
            };

        let [adj_u, adj_v] = self
            .adjacency_list
            .get_disjoint_mut([u as usize, v as usize])
            .unwrap();

        let changed = self.trader.trade(rng, (u, adj_u), (v, adj_v), |update| {
            self.update_buffer.push(update)
        });

        for update in &self.update_buffer {
            let adj = &mut self.adjacency_list[update.partner as usize];
            let idx = adj.iter().position(|&x| x == update.prev_of).unwrap();
            adj[idx] = update.now_with;
        }
        self.update_buffer.clear();

        changed as u64
    }

    fn edges(&self) -> impl Iterator<Item = Edge> {
        self.adjacency_list.iter().enumerate().flat_map(|(i, adj)| {
            adj.iter()
                .map(move |&j| Edge(i as Node, j))
                .filter(|e| e.is_normalized())
        })
    }

    fn update_adjacency_list(&mut self) {
        for adj in self.adjacency_list.iter_mut() {
            adj.sort_unstable();
        }
    }

    fn adjacency_list(&self) -> &Vec<Vec<Node>> {
        &self.adjacency_list
    }

    // fn wedges_with_center(&self, center: Node) -> impl Iterator<Item = Edge> {
    //     wedges_with_center_from_adj(self.adjacency_list.as_ref(), center)
    // }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct EdgeUpdate {
    partner: Node,
    prev_of: Node,
    now_with: Node,
}

#[derive(Clone)]
struct Trader {
    counter: Vec<u8>,
}

impl Trader {
    fn new(num_nodes: Node) -> Self {
        Self {
            counter: vec![0; num_nodes as usize],
        }
    }

    /// Carries out a Curveball Trade.
    /// Invariants (required and uphold):
    ///  - adj_u may not contain u
    ///  - adj_v may not contain v
    ///  - adj_u may not contain duplicates
    ///  - adj_v may not contain duplicates
    fn trade(
        &mut self,
        rng: &mut impl Rng,
        (u, adj_u): (Node, &mut [Node]),
        (v, adj_v): (Node, &mut [Node]),
        mut new_edge_callback: impl FnMut(EdgeUpdate),
    ) -> bool {
        const IN_ADJ_U: u8 = 1;
        const IN_ADJ_V: u8 = 2;

        let mut changed = false;

        debug_assert!(self.counter.iter().all(|&x| x == 0));
        for x in adj_u.iter() {
            self.counter[*x as usize] = IN_ADJ_U;
        }
        for x in adj_v.iter() {
            self.counter[*x as usize] |= IN_ADJ_V;
        }

        // counter[u] = 0 if u not in adj_u and not in adj_v
        // counter[u] = 1 if u     in adj_u and not in adj_v
        // counter[u] = 2 if u not in adj_u and     in adj_v
        // counter[u] = 3 if u     in adj_u and     in adj_v

        let common_u = partition_in_place(adj_u, |&x| {
            x == v || self.counter[x as usize] == IN_ADJ_U | IN_ADJ_V
        });
        let common_v = partition_in_place(adj_v, |&x| {
            x == u || self.counter[x as usize] == IN_ADJ_U | IN_ADJ_V
        });

        // actual trade of disjoint sets
        let (common_u, disjoint_u) = adj_u.split_at_mut(common_u);
        let (_common_v, disjoint_v) = adj_v.split_at_mut(common_v);

        let disjoint_u_len = disjoint_u.len();
        let total_length = disjoint_u.len() + disjoint_v.len();

        for idx in 0..disjoint_u_len {
            let partner_idx = rng.random_range(idx..total_length);
            if partner_idx < disjoint_u_len {
                disjoint_u.swap(partner_idx, idx);
            } else {
                std::mem::swap(
                    &mut disjoint_u[idx],
                    &mut disjoint_v[partner_idx - disjoint_u_len],
                );
                changed |= true;
            }
        }

        for &x in disjoint_u.iter() {
            if self.counter[x as usize] != IN_ADJ_U {
                new_edge_callback(EdgeUpdate {
                    partner: x,
                    prev_of: v,
                    now_with: u,
                });
            }
            self.counter[x as usize] = 0;
        }

        for &x in disjoint_v.iter() {
            if self.counter[x as usize] != IN_ADJ_V {
                new_edge_callback(EdgeUpdate {
                    partner: x,
                    prev_of: u,
                    now_with: v,
                });
            }
            self.counter[x as usize] = 0;
        }

        for x in common_u.iter() {
            self.counter[*x as usize] = 0;
        }
        self.counter[u as usize] = 0;

        changed
    }
}

fn partition_in_place<T>(s: &mut [T], mut pred: impl FnMut(&T) -> bool) -> usize {
    let mut i = 0;
    for j in 0..s.len() {
        if pred(&s[j]) {
            s.swap(i, j);
            i += 1;
        }
    }
    i // index of first `false`
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{adjvec_from_edgelist, compute_degrees, graph_from_edgelist};
    use rand::SeedableRng;
    use rand_pcg::Pcg64Mcg;
    use std::path::Path;

    #[test]
    fn test_curveball_with_refgraph() {
        let edges = graph_from_edgelist(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("reference_graphs")
                .join("pwl_n00100_ple2.1_mindeg1.edgelist"),
        )
        .collect_vec();
        assert!(edges.iter().all(|e| !e.is_loop()));
        let m = edges.len();

        let adj = adjvec_from_edgelist(100, edges);

        let mut rng = Pcg64Mcg::seed_from_u64(12343553);
        let mut cb = Curveball::new(adj);

        let edges_before = cb.edges().collect_vec();
        assert_eq!(edges_before.len(), m);
        assert!(edges_before.iter().all(|e| !e.is_loop()));

        let deg_before = compute_degrees(edges_before.iter().copied());

        cb.randomize(&mut rng, 10000);

        let edges_after = cb.edges().collect_vec();
        assert_eq!(edges_after.len(), m);
        let deg_after = compute_degrees(edges_after.iter().copied());

        assert_ne!(edges_before, edges_after);
        assert_eq!(deg_before, deg_after);
    }

    #[test]
    fn test_trader() {
        const COMMON_BEGINS_AT: Node = 0;
        const U_BEGINS_AT: Node = 10;
        const V_BEGINS_AT: Node = 20;

        const NODE_U: Node = 5;
        const NODE_V: Node = 6;

        const NUM_NODES: [Node; 3] = [0, 1, 3];

        const NO_YES: [bool; 2] = [false, true];

        let mut rng = Pcg64Mcg::seed_from_u64(12345678);

        let mut trader = Trader::new(50);

        for (((((_repeat, num_common), num_u), num_v), u_includes_v), v_includes_u) in (0..100)
            .cartesian_product(NUM_NODES)
            .cartesian_product(NUM_NODES)
            .cartesian_product(NUM_NODES)
            .cartesian_product(NO_YES)
            .cartesian_product(NO_YES)
        {
            let mut adj_u = (COMMON_BEGINS_AT..COMMON_BEGINS_AT + num_common).collect_vec();
            let mut adj_v = (COMMON_BEGINS_AT..COMMON_BEGINS_AT + num_common).collect_vec();

            if u_includes_v {
                adj_u.push(NODE_V);
            }
            if v_includes_u {
                adj_v.push(NODE_U);
            }

            adj_u.extend(U_BEGINS_AT..U_BEGINS_AT + num_u);
            adj_v.extend(V_BEGINS_AT..V_BEGINS_AT + num_v);

            // double check that all invariants are satisfied
            assert_adj_of(NODE_U, num_common + num_u + u_includes_v as Node, &adj_u);
            assert_adj_of(NODE_V, num_common + num_v + v_includes_u as Node, &adj_v);

            let copy_adj_u = adj_u.clone();
            let copy_adj_v = adj_v.clone();

            let mut joint_org = adj_u.iter().chain(&adj_v).copied().collect_vec();
            joint_org.sort_unstable();

            adj_u.shuffle(&mut rng);
            adj_v.shuffle(&mut rng);

            let mut changes = Vec::new();

            let changed = trader.trade(&mut rng, (NODE_U, &mut adj_u), (NODE_V, &mut adj_v), |u| {
                assert_ne!(u.partner, u.prev_of);
                assert_ne!(u.partner, u.now_with);
                assert!(u.prev_of == NODE_U || u.prev_of == NODE_V);
                assert!(u.now_with == NODE_U || u.now_with == NODE_V);
                assert_ne!(u.prev_of, u.now_with);
                changes.push(u);
            });

            assert_eq!(changes.is_empty(), !changed);
            assert_eq!(changes.len() % 2, 0);
            assert!(trader.counter.iter().all(|&x| x == 0));

            assert_adj_of(NODE_U, num_common + num_u + u_includes_v as Node, &adj_u);
            assert_adj_of(NODE_V, num_common + num_v + v_includes_u as Node, &adj_v);

            let mut joint_traded = adj_u.iter().chain(&adj_v).copied().collect_vec();
            joint_traded.sort_unstable();

            assert_eq!(joint_org, joint_traded);

            adj_u.sort_unstable();
            adj_v.sort_unstable();

            assert_eq!(adj_u == copy_adj_u, !changed);
            assert_eq!(adj_v == copy_adj_v, !changed);

            for x in copy_adj_u {
                assert_ne!(
                    changes.contains(&EdgeUpdate {
                        partner: x,
                        prev_of: NODE_U,
                        now_with: NODE_V
                    }),
                    adj_u.contains(&x)
                );
            }

            for x in copy_adj_v {
                assert_ne!(
                    changes.contains(&EdgeUpdate {
                        partner: x,
                        prev_of: NODE_V,
                        now_with: NODE_U
                    }),
                    adj_v.contains(&x)
                );
            }
        }
    }

    fn assert_adj_of(u: Node, deg: Node, adj: &[Node]) {
        assert_eq!(adj.len(), deg as usize);
        let mut vec = adj.to_vec();
        vec.sort_unstable();
        vec.dedup();
        assert_eq!(vec.len(), deg as usize);
        assert!(!vec.contains(&u));
    }
}
