use super::Ratings;

/// Cosine similarity of two users over the films both of them rated.
///
/// Returns a value in `[-1.0, 1.0]`, or `0.0` when they have no film in common.
pub fn cosine(a: &Ratings, b: &Ratings) -> f32 {
    let (mut dot, mut norm_a, mut norm_b) = (0.0, 0.0, 0.0);

    for (film, rating_a) in a {
        if let Some(rating_b) = b.get(film) {
            dot += rating_a * rating_b;
            norm_a += rating_a * rating_a;
            norm_b += rating_b * rating_b;
        }
    }

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot / (norm_a.sqrt() * norm_b.sqrt())
}

#[cfg(test)]
mod tests {
    use kernel::FilmId;

    use super::*;

    fn ratings(pairs: &[(i64, f32)]) -> Ratings {
        pairs
            .iter()
            .map(|&(film, rating)| (FilmId(film), rating))
            .collect()
    }

    #[test]
    fn identical_tastes_are_fully_similar() {
        let a = ratings(&[(1, 5.0), (2, 3.0)]);
        assert!((cosine(&a, &a) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn only_common_films_count() {
        let a = ratings(&[(1, 4.0), (2, 2.0), (3, 5.0)]);
        let b = ratings(&[(1, 4.0), (2, 2.0), (4, 1.0)]);
        assert!((cosine(&a, &b) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn no_common_films_means_no_similarity() {
        let a = ratings(&[(1, 5.0)]);
        let b = ratings(&[(2, 5.0)]);
        assert_eq!(cosine(&a, &b), 0.0);
    }
}
