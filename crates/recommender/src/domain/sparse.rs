//! Sparse matrix in compressed row form: only the cells that hold a value are stored.
//!
//! The normalized rating matrix is almost empty (a user rates a few dozen of thousands of films),
//! and an empty cell is 0. Stored densely it needs `users × films` numbers (8 GB for 100 000
//! users and 10 000 films); stored like this it needs one number per rating.

use nalgebra::DMatrix;

/// `rows × cols` matrix; cells that are not stored are 0.
#[derive(Debug, Clone)]
pub struct SparseMatrix {
    cols: usize,
    /// Row `r` is `columns[offsets[r]..offsets[r + 1]]` with the values at the same positions.
    offsets: Vec<usize>,
    columns: Vec<usize>,
    values: Vec<f64>,
}

impl SparseMatrix {
    /// Builds the matrix row by row: each row is its `(column, value)` cells.
    pub fn from_rows<R>(cols: usize, rows: impl IntoIterator<Item = R>) -> Self
    where
        R: IntoIterator<Item = (usize, f64)>,
    {
        let mut matrix = Self {
            cols,
            offsets: vec![0],
            columns: Vec::new(),
            values: Vec::new(),
        };
        for row in rows {
            for (column, value) in row {
                debug_assert!(column < cols);
                matrix.columns.push(column);
                matrix.values.push(value);
            }
            matrix.offsets.push(matrix.columns.len());
        }
        matrix
    }

    pub fn rows(&self) -> usize {
        self.offsets.len() - 1
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    /// The stored cells of `row` as `(column, value)`.
    pub fn row(&self, row: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        let cells = self.offsets[row]..self.offsets[row + 1];
        self.columns[cells.clone()]
            .iter()
            .copied()
            .zip(self.values[cells].iter().copied())
    }

    /// `self · x` for a dense `x` (`cols × n`); the result is `rows × n`.
    pub fn mul(&self, x: &DMatrix<f64>) -> DMatrix<f64> {
        assert_eq!(x.nrows(), self.cols);
        let n = x.ncols();
        // Row-major copies, so that one row of `x` is one contiguous slice.
        let x = row_major(x);
        let mut out = vec![0.0; self.rows() * n];
        for (r, out_row) in out.chunks_exact_mut(n.max(1)).enumerate().take(self.rows()) {
            for (column, value) in self.row(r) {
                let x_row = &x[column * n..(column + 1) * n];
                for (o, xv) in out_row.iter_mut().zip(x_row) {
                    *o += value * xv;
                }
            }
        }
        DMatrix::from_row_slice(self.rows(), n, &out)
    }

    /// `selfᵀ · y` for a dense `y` (`rows × n`); the result is `cols × n`.
    pub fn transpose_mul(&self, y: &DMatrix<f64>) -> DMatrix<f64> {
        assert_eq!(y.nrows(), self.rows());
        let n = y.ncols();
        let y = row_major(y);
        let mut out = vec![0.0; self.cols * n];
        for r in 0..self.rows() {
            let y_row = &y[r * n..(r + 1) * n];
            for (column, value) in self.row(r) {
                let out_row = &mut out[column * n..(column + 1) * n];
                for (o, yv) in out_row.iter_mut().zip(y_row) {
                    *o += value * yv;
                }
            }
        }
        DMatrix::from_row_slice(self.cols, n, &out)
    }

    /// The same matrix with every cell stored, for tests and small measurements.
    pub fn to_dense(&self) -> DMatrix<f64> {
        let mut dense = DMatrix::zeros(self.rows(), self.cols);
        for r in 0..self.rows() {
            for (column, value) in self.row(r) {
                dense[(r, column)] = value;
            }
        }
        dense
    }
}

/// The cells of `m` row after row (nalgebra stores them column after column).
fn row_major(m: &DMatrix<f64>) -> Vec<f64> {
    let (rows, cols) = m.shape();
    let mut out = Vec::with_capacity(rows * cols);
    for r in 0..rows {
        out.extend(m.row(r).iter().copied());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ```text
    /// 1 0 2
    /// 0 0 0
    /// 0 3 0
    /// ```
    fn example() -> SparseMatrix {
        SparseMatrix::from_rows(3, [vec![(0, 1.0), (2, 2.0)], vec![], vec![(1, 3.0)]])
    }

    #[test]
    fn empty_rows_and_cells_are_zero() {
        let m = example();
        assert_eq!((m.rows(), m.cols()), (3, 3));
        assert_eq!(m.row(1).count(), 0);
        let dense = DMatrix::from_row_slice(3, 3, &[1.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0]);
        assert_eq!(m.to_dense(), dense);
    }

    #[test]
    fn products_match_the_dense_matrix() {
        let m = example();
        let dense = m.to_dense();
        let x = DMatrix::from_row_slice(3, 2, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(m.mul(&x), &dense * &x);
        assert_eq!(m.transpose_mul(&x), dense.transpose() * &x);
    }

    #[test]
    fn a_matrix_without_rows_multiplies_to_nothing() {
        let m = SparseMatrix::from_rows(4, Vec::<Vec<(usize, f64)>>::new());
        assert_eq!(m.mul(&DMatrix::zeros(4, 2)).shape(), (0, 2));
        assert_eq!(m.transpose_mul(&DMatrix::zeros(0, 2)), DMatrix::zeros(4, 2));
    }
}
