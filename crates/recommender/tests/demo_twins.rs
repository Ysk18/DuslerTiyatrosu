//! The demo ratings (WBS-17.4) give the taste groups they were written for. If a change to the
//! engine or to the thresholds breaks these pairs, the demo would show wrong film twins.

#[path = "../fixtures/demo.rs"]
mod demo;

use demo::Demo;
use kernel::FilmId;
use recommender::favorites::{shared_favorites, their_loved_unseen};
use recommender::taste::TasteModel;

fn first_twin(demo: &Demo, model: &TasteModel, username: &str) -> String {
    let twins = model.twins(demo.user(username));
    demo.username(twins[0].user).to_owned()
}

#[test]
fn every_demo_user_gets_a_full_list() {
    let demo = Demo::load();
    let model = TasteModel::fit(demo.ratings());
    for user in demo.users() {
        assert_eq!(model.twins(user).len(), 5, "{}", demo.username(user));
    }
}

#[test]
fn art_house_fans_are_each_others_first_twin() {
    let demo = Demo::load();
    let model = TasteModel::fit(demo.ratings());
    assert_eq!(first_twin(&demo, &model, "ada"), "deniz");
    assert_eq!(first_twin(&demo, &model, "deniz"), "ada");
}

#[test]
fn action_fans_are_each_others_first_twin() {
    let demo = Demo::load();
    let model = TasteModel::fit(demo.ratings());
    assert_eq!(first_twin(&demo, &model, "baran"), "cem");
    assert_eq!(first_twin(&demo, &model, "cem"), "baran");
}

/// firat dislikes art-house, so he is no twin of the art-house fans. (baran, who also loves the
/// action films they dislike, is even further away, so firat is not necessarily last.)
#[test]
fn the_art_house_hater_scores_negative_for_the_art_house_fans() {
    let demo = Demo::load();
    let model = TasteModel::fit(demo.ratings());
    let firat = demo.user("firat");
    for fan in ["ada", "deniz"] {
        let twins = model.twins(demo.user(fan));
        let score = twins
            .iter()
            .find(|t| t.user == firat)
            .expect("listed")
            .score;
        assert!(score < 0.0, "{fan}: firat scores {score}");
    }
}

/// Only firat rated the horror films. With unrated cells filled with the film mean (the Python
/// prototype), they looked loved by everyone: firat became the first twin of the action fans and
/// the horror films came first in baran's predictions.
#[test]
fn films_rated_by_a_single_user_do_not_make_everyone_look_like_them() {
    let demo = Demo::load();
    let model = TasteModel::fit(demo.ratings());
    let baran = demo.user("baran");

    let gladiator = model.predict(baran, FilmId(98)).expect("known");
    for horror in [694, 419430, 493922] {
        let predicted = model.predict(baran, FilmId(horror)).expect("known");
        assert!(
            predicted < gladiator,
            "{}: {predicted} ≥ {gladiator}",
            demo.title(FilmId(horror))
        );
    }
}

#[test]
fn ada_and_deniz_share_their_favorites_and_discover_each_others() {
    let demo = Demo::load();
    let (ada, deniz) = (demo.user("ada"), demo.user("deniz"));

    let shared = shared_favorites(demo.ratings_of(ada), demo.ratings_of(deniz));
    assert!(shared.contains(&FilmId(843)), "In the Mood for Love");

    // deniz loves Stalker, ada has not watched it; ada loves Portrait of a Lady on Fire.
    let for_ada = their_loved_unseen(&demo.watched(ada), demo.ratings_of(deniz));
    assert!(for_ada.contains(&FilmId(1398)), "Stalker");
    let for_deniz = their_loved_unseen(&demo.watched(deniz), demo.ratings_of(ada));
    assert!(
        for_deniz.contains(&FilmId(531428)),
        "Portrait of a Lady on Fire"
    );
}
