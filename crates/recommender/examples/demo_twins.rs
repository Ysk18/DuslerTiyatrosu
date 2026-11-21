//! Prints the "Find your film twin" lists of the demo users, so the taste groups of the demo
//! data (WBS-17.4) can be checked by eye.
//!
//! ```text
//! cargo run -p recommender --example demo_twins
//! ```

#[path = "../fixtures/demo.rs"]
mod demo;

use demo::Demo;
use kernel::FilmId;
use recommender::favorites::{shared_favorites, their_loved_unseen};
use recommender::taste::TasteModel;

fn main() {
    let demo = Demo::load();
    let model = TasteModel::fit(demo.ratings());

    println!(
        "Film twins of the demo users (k = {}), best match first\n",
        model.k()
    );

    for user in demo.users() {
        let twins = model.twins(user);
        let list = twins
            .iter()
            .map(|t| format!("{} {:.2}", demo.username(t.user), t.score))
            .collect::<Vec<_>>()
            .join(", ");
        println!("{} → {list}", demo.username(user));

        for twin in &twins {
            let shared = shared_favorites(demo.ratings_of(user), demo.ratings_of(twin.user));
            let unseen = their_loved_unseen(&demo.watched(user), demo.ratings_of(twin.user));
            println!("  {}", demo.username(twin.user));
            println!("    shared favorites:           {}", titles(&demo, &shared));
            println!(
                "    they loved, you haven't seen: {}",
                titles(&demo, &unseen)
            );
        }
        println!();
    }
}

fn titles(demo: &Demo, films: &[FilmId]) -> String {
    if films.is_empty() {
        return "-".to_owned();
    }
    films
        .iter()
        .map(|&f| demo.title(f))
        .collect::<Vec<_>>()
        .join(", ")
}
