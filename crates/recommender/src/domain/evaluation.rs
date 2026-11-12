//! Offline quality check of the engine: mean absolute error (MAE) on held-out ratings.
//!
//! Used by the tests below, and later to reconsider the provisional thresholds with real data.

use std::collections::HashMap;

use kernel::{FilmId, UserId};

use super::Ratings;
use super::taste::TasteModel;

/// A rating kept out of training: who rated which film, and the rating they gave.
pub type HeldOut = (UserId, FilmId, f32);

/// Mean absolute error of the model's predictions for the held-out ratings.
/// Ratings the model cannot predict (unknown user or film) are skipped.
pub fn model_mae(model: &TasteModel, held_out: &[HeldOut]) -> f64 {
    mae(held_out
        .iter()
        .filter_map(|&(user, film, actual)| Some((model.predict(user, film)?, actual))))
}

/// Mean absolute error of the baseline that predicts each user's mean training rating.
pub fn user_mean_mae(train: &HashMap<UserId, Ratings>, held_out: &[HeldOut]) -> f64 {
    mae(held_out.iter().filter_map(|&(user, _, actual)| {
        let ratings = train.get(&user).filter(|r| !r.is_empty())?;
        let mean = ratings.values().sum::<f32>() / ratings.len() as f32;
        Some((mean, actual))
    }))
}

/// Mean of `|predicted - actual|`; `0.0` for no pairs.
fn mae(pairs: impl Iterator<Item = (f32, f32)>) -> f64 {
    let (sum, count) = pairs.fold((0.0, 0_u32), |(sum, count), (predicted, actual)| {
        (sum + f64::from((predicted - actual).abs()), count + 1)
    });
    if count == 0 {
        0.0
    } else {
        sum / f64::from(count)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    /// Small deterministic generator, so the data is the same on every run and every machine.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0 >> 33
        }

        /// Uniform in `[0, 1)`.
        fn unit(&mut self) -> f32 {
            (self.next() % 10_000) as f32 / 10_000.0
        }
    }

    const USERS: u128 = 60;
    const FILMS: i64 = 40;
    const GROUPS: u128 = 3;

    /// Users fall into three taste groups; each group loves a third of the films and dislikes
    /// the rest. Ratings get noise, are rounded to half stars and kept in 0.5–5. Each user
    /// rates about 60% of the films; every fifth rating is held out for testing.
    fn split() -> (HashMap<UserId, Ratings>, Vec<HeldOut>) {
        let mut rng = Lcg(42);
        let mut train = HashMap::new();
        let mut held_out = Vec::new();
        let mut counter = 0_u32;

        for u in 0..USERS {
            let user = UserId(Uuid::from_u128(u + 1));
            let group = (u % GROUPS) as i64;
            let mut ratings = Ratings::new();
            for f in 0..FILMS {
                if rng.unit() > 0.6 {
                    continue;
                }
                let loved = f % GROUPS as i64 == group;
                let base = if loved { 4.5 } else { 1.5 };
                let noisy = base + (rng.unit() - 0.5) * 1.5;
                let rating = ((noisy * 2.0).round() / 2.0).clamp(0.5, 5.0);

                counter += 1;
                if counter.is_multiple_of(5) {
                    held_out.push((user, FilmId(f + 1), rating));
                } else {
                    ratings.insert(FilmId(f + 1), rating);
                }
            }
            train.insert(user, ratings);
        }
        (train, held_out)
    }

    #[test]
    fn the_model_beats_the_user_mean_baseline() {
        let (train, held_out) = split();
        let model = TasteModel::fit(&train);

        let model_error = model_mae(&model, &held_out);
        let baseline_error = user_mean_mae(&train, &held_out);

        assert!(
            model_error < baseline_error * 0.7,
            "model MAE {model_error:.3} should be at least 30% below the user-mean baseline {baseline_error:.3}"
        );
        assert!(
            model_error < 1.0,
            "model MAE {model_error:.3} on a 0.5–5 scale"
        );
    }

    /// With every film as a neighbor, the Python formula let dissimilar films pull predictions
    /// to the wrong end of the scale (MAE about 2.1 on this data). Only positive similarities
    /// are used now, so a large neighborhood stays as good as the default one.
    #[test]
    fn a_large_neighborhood_does_not_break_predictions() {
        let (train, held_out) = split();
        let model = TasteModel::fit(&train);

        let every_film = mae(held_out.iter().filter_map(|&(user, film, actual)| {
            Some((
                model.predict_with_neighbors(user, film, FILMS as usize)?,
                actual,
            ))
        }));
        let baseline_error = user_mean_mae(&train, &held_out);

        assert!(
            every_film < baseline_error * 0.7,
            "MAE {every_film:.3} with every film as a neighbor, baseline {baseline_error:.3}"
        );
    }

    /// The Python prototype's means were divided by all cells, so its predictions were close to
    /// zero (MAE about 6.7 on a 1–10 scale). Predictions must stay on the rating scale.
    #[test]
    fn predictions_stay_on_the_rating_scale() {
        let (train, held_out) = split();
        let model = TasteModel::fit(&train);

        for &(user, film, _) in &held_out {
            let predicted = model.predict(user, film).expect("known user and film");
            assert!((0.5..=5.0).contains(&predicted), "{predicted}");
        }
    }

    #[test]
    fn unknown_users_and_films_are_not_predicted() {
        let (train, _) = split();
        let model = TasteModel::fit(&train);
        let known_user = UserId(Uuid::from_u128(1));

        assert_eq!(model.predict(UserId(Uuid::from_u128(999)), FilmId(1)), None);
        assert_eq!(model.predict(known_user, FilmId(999)), None);
    }

    #[test]
    fn mae_of_perfect_predictions_is_zero() {
        assert_eq!(mae([(4.0, 4.0), (2.5, 2.5)].into_iter()), 0.0);
        assert!((mae([(4.0, 3.0), (2.0, 3.0)].into_iter()) - 1.0).abs() < 1e-9);
    }
}
