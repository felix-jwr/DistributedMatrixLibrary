use std::ptr::null;

use super::node::Node;

pub struct Size {
    rows: usize,
    cols: usize,
}

impl Size {
    fn new(rows: usize, cols: usize) -> Self {
        Self { rows, cols }
    }

    fn rows(&self) -> usize {
        self.rows
    }

    fn cols(&self) -> usize {
        self.cols
    }
}

pub struct DistributedMatrix {
    size: Size,
    nodes: Vec<Node>,
    n_nodes: usize,
}

impl DistributedMatrix {
    pub fn new(rows: usize, cols: usize, n_nodes: usize) -> Self {
        let size = Size { rows, cols };
        let nodes = null(); // TODO: implement node creation
        Self {
            size,
            nodes,
            n_nodes,
        }
    }
}
