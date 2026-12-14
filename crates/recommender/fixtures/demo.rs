//! Loader of `demo_ratings.json`, shared by the demo test and the `demo_twins` example through
//! `#[path]`, so both read the same data.
#![allow(
    dead_code,
    reason = "each includer uses a different part of the loader"
)]

use std::collections::{HashMap, HashSet};

use kernel::{FilmId, UserId};
use recommender::Ratings;
use serde::Deserialize;

#[derive(Deserialize)]
struct Raw {
    users: Vec<User>,
    films: Vec<Film>,
    /// username → (TMDB film id as text → rating)
    ratings: HashMap<String, HashMap<String, f32>>,
}

#[derive(Deserialize)]
struct User {
    id: UserId,
    username: String,
}

#[derive(Deserialize)]
struct Film {
    id: i64,
    title: String,
}

/// The demo data, with lookups by username and film id.
pub struct Demo {
    users: Vec<User>,
    titles: HashMap<FilmId, String>,
    ratings: HashMap<UserId, Ratings>,
}

impl Demo {
    pub fn load() -> Self {
        let raw: Raw = serde_json::from_str(include_str!("demo_ratings.json"))
            .expect("demo_ratings.json is valid");

        let titles = raw
            .films
            .into_iter()
            .map(|f| (FilmId(f.id), f.title))
            .collect::<HashMap<_, _>>();

        let mut ratings = HashMap::new();
        for user in &raw.users {
            let given = raw.ratings.get(&user.username).cloned().unwrap_or_default();
            let parsed: Ratings = given
                .into_iter()
                .map(|(film, rating)| {
                    let film = FilmId(film.parse().expect("film ids are numbers"));
                    assert!(titles.contains_key(&film), "{film} is not in the film list");
                    (film, rating)
                })
                .collect();
            ratings.insert(user.id, parsed);
        }

        Self {
            users: raw.users,
            titles,
            ratings,
        }
    }

    /// Demo users in the order of the file.
    pub fn users(&self) -> impl Iterator<Item = UserId> + '_ {
        self.users.iter().map(|u| u.id)
    }

    pub fn user(&self, username: &str) -> UserId {
        self.users
            .iter()
            .find(|u| u.username == username)
            .unwrap_or_else(|| panic!("no demo user {username}"))
            .id
    }

    pub fn username(&self, id: UserId) -> &str {
        self.users
            .iter()
            .find(|u| u.id == id)
            .map_or("?", |u| u.username.as_str())
    }

    pub fn title(&self, film: FilmId) -> &str {
        self.titles.get(&film).map_or("?", String::as_str)
    }

    pub fn ratings(&self) -> &HashMap<UserId, Ratings> {
        &self.ratings
    }

    pub fn ratings_of(&self, user: UserId) -> &Ratings {
        &self.ratings[&user]
    }

    /// Films the user watched. The fixture has no diary, so a rated film counts as watched.
    pub fn watched(&self, user: UserId) -> HashSet<FilmId> {
        self.ratings_of(user).keys().copied().collect()
    }
}
