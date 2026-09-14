use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
};
use log::info;

pub type Node = u32;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Edge(pub Node, pub Node);

impl Edge {
    //returns true if an edge is normalized i.e. the node with smaller index comes first
    pub fn is_normalized(&self) -> bool {
        self.0 < self.1
    }

    // normalizes an edge
    pub fn normalized(&self) -> Edge {
        if self.is_normalized() {
            *self
        } else {
            self.flipped()
        }
    }

    // flips the nodes of the edge
    pub fn flipped(&self) -> Edge {
        Edge(self.1, self.0)
    }

    // checks if the edge is a self loop
    pub fn is_loop(&self) -> bool {
        self.0 == self.1
    }
}

/// Reads all edges from a file on disk (formated as an edge list) and
/// returns an iterator over all edges
pub fn graph_from_edgelist(path: &std::path::Path) -> impl Iterator<Item = Edge> {
    info!("Reading {} from disk", path.to_str().unwrap());

    let edge_list_file = File::open(path).unwrap();
    let edge_list_lines = BufReader::new(edge_list_file);

    edge_list_lines.lines().map(|line| {
        let edge = line.unwrap();
        let (v1, v2) = edge.split_once(' ').unwrap();
        Edge(v1.parse::<u32>().unwrap(), v2.parse::<u32>().unwrap())
    })
}