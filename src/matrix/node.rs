#[derive(Debug)]
pub struct Node {
    id: usize,
    row_offset: usize,
    n_cols: usize,
    data: Vec<f64>,
}

impl Node {
    pub fn new(id: usize, row_offset: usize, n_cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(
            data.len() % n_cols,
            0,
            "data length must be divisible by n_cols"
        );

        Self {
            id,
            row_offset,
            n_cols,
            data,
        }
    }

    pub fn row(&self, local_row: usize) -> &[f64] {
        let start = local_row * self.n_cols;
        &self.data[start..start + self.n_cols]
    }

    pub fn row_mut(&mut self, local_row: usize) -> &mut [f64] {
        let start = local_row * self.n_cols;
        &mut self.data[start..start + self.n_cols]
    }

    pub fn n_rows(&self) -> usize {
        self.data.len() / self.n_cols
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn row_offset(&self) -> usize {
        self.row_offset
    }

    pub fn n_cols(&self) -> usize {
        self.n_cols
    }

    fn check_local_row_valid(&self, local_row: usize) {
        let n_rows = self.n_rows();
        assert!(
            local_row < n_rows,
            "row index {local_row} out of range (n_rows = {n_rows})",
        );
    }
}
