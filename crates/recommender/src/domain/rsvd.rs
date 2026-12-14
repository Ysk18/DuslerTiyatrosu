//! Randomized truncated SVD of a sparse matrix (Halko, Martinsson and Tropp, "Finding structure
//! with randomness", 2011, algorithms 4.4 and 5.1).
//!
//! The engine needs only the `k` largest singular values and their vectors. A full SVD computes
//! all of them from a dense matrix, which is what made the fit slow and memory-hungry. This
//! method multiplies the sparse matrix with a few dozen random vectors to find the directions
//! that matter, and then runs a small exact SVD inside them. Its cost grows with the number of
//! ratings, not with `users × films`.
//!
//! It is an approximation when the matrix has more than `k + OVERSAMPLE` rows and columns; power
//! iterations make it close (measured against the exact SVD in `examples/scale_check.rs` and on
//! real ratings in `examples/quality_check.rs`).
//! When the matrix is smaller than that, the random vectors span everything and the result is
//! the exact SVD.
//!
//! The random numbers come from a fixed seed: the same ratings always give the same model.

use nalgebra::{DMatrix, SVD};

use super::sparse::SparseMatrix;

/// Extra random directions beyond `k`; they absorb the error of the directions that are cut.
///
/// Provisional — to be reconsidered later. On MovieLens 100k, 10 extra directions with 4 power
/// iterations lowered the twin agreement from +0.217 (exact SVD) to +0.207; 40 with 8 gives
/// +0.216 and still fits in 0.1 s.
const OVERSAMPLE: usize = 40;

/// Rounds of multiplying by the matrix and its transpose. Each round sharpens the difference
/// between the directions that matter and the rest; rating matrices need it because their
/// singular values fall slowly.
///
/// Provisional — to be reconsidered later (accuracy against time, see `OVERSAMPLE`).
const POWER_ITERATIONS: usize = 8;

/// Seed of the random test matrix.
const SEED: u64 = 0x5eed_501a_2150;

/// The `k` largest singular values of a matrix, largest first, with their vectors.
#[derive(Debug, Clone)]
pub struct TruncatedSvd {
    /// `rows × k`; column `c` belongs to `singular_values[c]`.
    pub u: DMatrix<f64>,
    pub singular_values: Vec<f64>,
    /// `k × cols`; row `c` belongs to `singular_values[c]`.
    pub v_t: DMatrix<f64>,
}

/// Computes the `k` largest singular values and vectors of `a` (`k` is clamped to its size).
pub fn truncated_svd(a: &SparseMatrix, k: usize) -> TruncatedSvd {
    let smaller_side = a.rows().min(a.cols());
    let k = k.min(smaller_side);
    let sample = (k + OVERSAMPLE).min(smaller_side);
    if k == 0 {
        return TruncatedSvd {
            u: DMatrix::zeros(a.rows(), 0),
            singular_values: Vec::new(),
            v_t: DMatrix::zeros(0, a.cols()),
        };
    }

    // An orthonormal basis `q` (`rows × sample`) of the directions `a` stretches most.
    let mut rng = Gaussian::new(SEED);
    let random = DMatrix::from_fn(a.cols(), sample, |_, _| rng.next());
    let mut q = orthonormal(a.mul(&random));
    for _ in 0..POWER_ITERATIONS {
        let back = orthonormal(a.transpose_mul(&q));
        q = orthonormal(a.mul(&back));
    }

    // `a ≈ q·b` with the small `b = qᵀ·a` (`sample × cols`); the exact SVD of `b` finishes it.
    let b = a.transpose_mul(&q).transpose();
    let SVD {
        u,
        v_t,
        singular_values: s,
    } = b.svd(true, true);
    let (Some(u), Some(v_t)) = (u, v_t) else {
        // Both factors were requested above, so nalgebra always returns them.
        return TruncatedSvd {
            u: DMatrix::zeros(a.rows(), 0),
            singular_values: Vec::new(),
            v_t: DMatrix::zeros(0, a.cols()),
        };
    };

    // Keep the k largest singular values, whatever order the decomposition returns.
    let mut order: Vec<usize> = (0..s.len()).collect();
    order.sort_by(|&x, &y| s[y].total_cmp(&s[x]));
    order.truncate(k);

    let u_small = DMatrix::from_fn(u.nrows(), k, |i, c| u[(i, order[c])]);
    TruncatedSvd {
        u: q * u_small,
        singular_values: order.iter().map(|&c| s[c]).collect(),
        v_t: DMatrix::from_fn(k, a.cols(), |c, j| v_t[(order[c], j)]),
    }
}

/// An orthonormal basis of the columns of `m` (the thin Q of its QR decomposition).
fn orthonormal(m: DMatrix<f64>) -> DMatrix<f64> {
    m.qr().q()
}

/// Standard normal numbers from a fixed seed (SplitMix64 and the Box–Muller transform).
struct Gaussian {
    state: u64,
    spare: Option<f64>,
}

impl Gaussian {
    fn new(seed: u64) -> Self {
        Self {
            state: seed,
            spare: None,
        }
    }

    /// Uniform in `(0, 1]`.
    fn uniform(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        ((z >> 11) as f64 + 1.0) / (1_u64 << 53) as f64
    }

    fn next(&mut self) -> f64 {
        if let Some(spare) = self.spare.take() {
            return spare;
        }
        let radius = (-2.0 * self.uniform().ln()).sqrt();
        let angle = std::f64::consts::TAU * self.uniform();
        self.spare = Some(radius * angle.sin());
        radius * angle.cos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `rows × cols` matrix with about a third of its cells filled, from a fixed seed.
    fn sparse(rows_count: usize, cols: usize, seed: u64) -> SparseMatrix {
        let mut rng = Gaussian::new(seed);
        let mut rows = Vec::new();
        for _ in 0..rows_count {
            let mut row = Vec::new();
            for c in 0..cols {
                if rng.uniform() < 0.35 {
                    row.push((c, rng.next()));
                }
            }
            rows.push(row);
        }
        SparseMatrix::from_rows(cols, rows)
    }

    /// Exact singular values of `a`, largest first.
    fn exact_singular_values(a: &SparseMatrix) -> Vec<f64> {
        let mut s: Vec<f64> = a.to_dense().singular_values().iter().copied().collect();
        s.sort_by(|x, y| y.total_cmp(x));
        s
    }

    fn rebuilt(svd: &TruncatedSvd) -> DMatrix<f64> {
        let s = DMatrix::from_diagonal(&nalgebra::DVector::from_vec(svd.singular_values.clone()));
        &svd.u * s * &svd.v_t
    }

    /// Smaller than `k + OVERSAMPLE` on one side: nothing is cut, so the result is exact.
    #[test]
    fn a_small_matrix_is_decomposed_exactly() {
        let a = sparse(12, 30, 1);
        let svd = truncated_svd(&a, 12);

        let exact = exact_singular_values(&a);
        for (got, want) in svd.singular_values.iter().zip(&exact) {
            assert!((got - want).abs() < 1e-9, "{got} vs {want}");
        }
        let error = (rebuilt(&svd) - a.to_dense()).abs().max();
        assert!(error < 1e-9, "rebuild error {error}");
    }

    #[test]
    fn singular_values_are_sorted_and_vectors_are_orthonormal() {
        let a = sparse(40, 25, 2);
        let svd = truncated_svd(&a, 8);

        assert_eq!(svd.singular_values.len(), 8);
        assert!(svd.singular_values.windows(2).all(|w| w[0] >= w[1]));
        assert_eq!(svd.u.shape(), (40, 8));
        assert_eq!(svd.v_t.shape(), (8, 25));
        let identity = DMatrix::identity(8, 8);
        assert!((svd.u.transpose() * &svd.u - &identity).abs().max() < 1e-9);
        assert!((&svd.v_t * svd.v_t.transpose() - &identity).abs().max() < 1e-9);
    }

    /// Larger than `k + OVERSAMPLE` on both sides, so the result is an approximation: the
    /// largest singular values must still be within 1% of the exact ones.
    #[test]
    fn a_larger_matrix_is_approximated_closely() {
        let a = sparse(120, 90, 3);
        let k = 10;
        let svd = truncated_svd(&a, k);

        let exact = exact_singular_values(&a);
        for (got, want) in svd.singular_values.iter().zip(&exact) {
            assert!((got - want).abs() / want < 0.01, "{got} vs {want}");
        }
    }

    #[test]
    fn the_same_matrix_gives_the_same_result() {
        let a = sparse(60, 50, 4);
        let (first, second) = (truncated_svd(&a, 5), truncated_svd(&a, 5));
        assert_eq!(first.u, second.u);
        assert_eq!(first.singular_values, second.singular_values);
        assert_eq!(first.v_t, second.v_t);
    }

    /// Every user gave every film the same rating: nothing is left after the baseline.
    #[test]
    fn a_matrix_of_zeros_has_zero_singular_values_and_no_nan() {
        let a = SparseMatrix::from_rows(6, (0..5).map(|_| (0..6).map(|c| (c, 0.0))));
        let svd = truncated_svd(&a, 3);
        assert!(svd.singular_values.iter().all(|&s| s == 0.0));
        assert!(svd.u.iter().chain(svd.v_t.iter()).all(|x| x.is_finite()));
    }

    #[test]
    fn an_empty_matrix_gives_an_empty_result() {
        let a = SparseMatrix::from_rows(0, Vec::<Vec<(usize, f64)>>::new());
        let svd = truncated_svd(&a, 5);
        assert!(svd.singular_values.is_empty());
    }
}
