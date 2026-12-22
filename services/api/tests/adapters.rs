//! Adapters in `services/api` that connect same-layer areas (moderation contract, K1).

use std::sync::Arc;

use api::{
    AppState,
    adapters::{
        MetInChatOrMatches, ModerationTextScreen, NoticeSubjectsAdapter, ProfileAboutSource,
        ProfileChatPhotos, ProfileListSource, ProfileRatingsSource, ProfileReviewSource,
    },
};
use chat::{NewRoom, RoomKind, RoomNames};
use identity::mail::MemoryMailer;
use kernel::{Actor, AppError, FilmEventId, FilmId, MovieNightId, Role, RoomId, SessionId, UserId};
use moderation::{ContentSnapshot, ContentSource, ModerationService};
use notification::{NoticeSubjects, Subject, SubjectFilm, SubjectOf};
use profile::{ListTexts, LogFilm, ProfileText, TextScreen};
use recommender::RatingsSource;
use screenings::{NewFilmEvent, NewMovieNight, ScreeningSubjects};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn profile_texts_go_through_the_moderation_screen(db: PgPool) {
    let (identity, _) = identity::testing::test_service(db.clone());
    let screen = ModerationTextScreen::new(ModerationService::new(db, identity));
    let author = UserId(Uuid::now_v7());

    let bio = screen
        .screen(author, ProfileText::Profile(author), "Film lover.")
        .await;
    assert!(bio.is_ok(), "{bio:?}");

    let review = screen
        .screen(
            author,
            ProfileText::Review(Uuid::now_v7()),
            "watch it free at http://site.example",
        )
        .await;
    assert!(matches!(review, Err(AppError::Validation(_))), "{review:?}");

    let list = screen
        .screen(
            author,
            ProfileText::List(Uuid::now_v7()),
            "Rainy Sunday films",
        )
        .await;
    assert!(list.is_ok(), "{list:?}");
}

/// Moderation reads and removes reviews through profile (K5, FR-15.6).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn moderation_reads_and_removes_reviews_through_profile(db: PgPool) {
    sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES (1, 'A', 'A')")
        .execute(&db)
        .await
        .unwrap();
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, identity::testing::test_config(), mailer.clone());
    let user = identity::testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    let entry = state
        .profile
        .log_film(
            user,
            LogFilm {
                film: FilmId(1),
                watched_on: "2026-11-01".to_owned(),
                rating: None,
                rewatch: false,
            },
        )
        .await
        .unwrap();
    state
        .profile
        .write_review(user, entry, "Reported.", false)
        .await
        .unwrap();
    let id = state.profile.diary(user, None, None).await.unwrap()[0]
        .review
        .clone()
        .unwrap()
        .id;
    let source = ProfileReviewSource::new(state.profile.review_source());
    let moderator = Actor {
        id: UserId(Uuid::now_v7()),
        role: Role::Moderator,
        session: SessionId(Uuid::now_v7()),
    };

    assert_eq!(
        source.snapshot(&moderator, id).await.unwrap(),
        ContentSnapshot {
            author: user,
            text: "Reported.".to_owned()
        }
    );
    source.remove(id).await.unwrap();
    assert!(matches!(
        source.snapshot(&moderator, id).await,
        Err(AppError::NotFound)
    ));
}

/// The recommender reads profile's ratings and watched films (recommender D10).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_recommender_reads_ratings_and_watched_films_from_profile(db: PgPool) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (1, 'A', 'A'), (2, 'B', 'B')",
    )
    .execute(&db)
    .await
    .unwrap();
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, identity::testing::test_config(), mailer.clone());
    let user = identity::testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    state.profile.rate(user, FilmId(1), 4.5).await.unwrap();
    state
        .profile
        .log_film(
            user,
            LogFilm {
                film: FilmId(2),
                watched_on: "2026-11-01".to_owned(),
                rating: None,
                rewatch: false,
            },
        )
        .await
        .unwrap();
    let source = ProfileRatingsSource::new(state.profile.clone());

    assert_eq!(source.all_ratings().await.unwrap()[&user][&FilmId(1)], 4.5);
    assert_eq!(source.ratings_of(&[user]).await.unwrap()[&user].len(), 1);
    let watched = source.watched_films(&[user]).await.unwrap();
    assert!(watched[&user].contains(&FilmId(1)) && watched[&user].contains(&FilmId(2)));
}

/// Moderation reads and removes custom lists through profile (K5, FR-15.6).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn moderation_reads_and_removes_lists_through_profile(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, identity::testing::test_config(), mailer.clone());
    let user = identity::testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    let list = state
        .profile
        .create_list(
            user,
            ListTexts {
                title: "Reported".to_owned(),
                description: None,
            },
        )
        .await
        .unwrap();
    let source = ProfileListSource::new(state.profile.list_source());
    let moderator = Actor {
        id: UserId(Uuid::now_v7()),
        role: Role::Moderator,
        session: SessionId(Uuid::now_v7()),
    };

    assert_eq!(
        source.snapshot(&moderator, list).await.unwrap(),
        ContentSnapshot {
            author: user,
            text: "Reported".to_owned()
        }
    );
    source.remove(list).await.unwrap();
    assert!(matches!(
        source.snapshot(&moderator, list).await,
        Err(AppError::NotFound)
    ));
}

/// Moderation reads a whole profile and removes its display name, bio and photo together
/// through profile (K5, `ContentKind::User`, FR-15.6); the account stays visible.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn moderation_reads_and_clears_profiles_through_profile(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), identity::testing::test_config(), mailer.clone());
    let user = identity::testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    let source = ProfileAboutSource::new(state.profile.about_source());
    let moderator = Actor {
        id: UserId(Uuid::now_v7()),
        role: Role::Moderator,
        session: SessionId(Uuid::now_v7()),
    };
    let visitor = Actor {
        id: UserId(Uuid::now_v7()),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let empty = ContentSnapshot {
        author: user,
        text: "Display name: (none)\nBio: (none)\nPhoto: (none)".to_owned(),
    };

    // Nothing set yet: the account can still be reported as a whole.
    assert_eq!(source.snapshot(&visitor, user.0).await.unwrap(), empty);

    state
        .profile
        .set_about(user, Some("Ada"), Some("Night films."))
        .await
        .unwrap();
    state
        .profile
        .set_photo(user, &profile::photo_samples::png(64, 64, "x"))
        .await
        .unwrap();
    assert_eq!(
        source.snapshot(&moderator, user.0).await.unwrap(),
        ContentSnapshot {
            author: user,
            text: "Display name: Ada\nBio: Night films.\nPhoto: set".to_owned()
        }
    );

    source.remove(user.0).await.unwrap();
    source.remove(user.0).await.unwrap();
    assert_eq!(source.snapshot(&moderator, user.0).await.unwrap(), empty);
    let lobby = state.profile.lobby(None, "ada").await.unwrap();
    assert_eq!(
        (lobby.display_name, lobby.bio, lobby.photo_version),
        (None, None, None)
    );
    assert!(matches!(
        state.profile.visible_photo(Some(&moderator), "ada").await,
        Err(AppError::NotFound)
    ));

    // Unknown and hidden users are not found, except by staff for a hidden one.
    assert!(matches!(
        source.snapshot(&moderator, Uuid::now_v7()).await,
        Err(AppError::NotFound)
    ));
    identity::testing::suspend(&db, user).await;
    assert!(matches!(
        source.snapshot(&visitor, user.0).await,
        Err(AppError::NotFound)
    ));
    assert!(source.snapshot(&moderator, user.0).await.is_ok());
}

// Notice subjects (BG-SOC-07): the names notification keeps, read from each area

/// A state with the film 965150 and the logged-in user `ada`, and the adapter over its areas.
async fn subjects_of(db: PgPool) -> (AppState, NoticeSubjectsAdapter, Actor) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, poster_path)
         VALUES (965150, 'Aftersun', 'Aftersun', '/aftersun.jpg')",
    )
    .execute(&db)
    .await
    .unwrap();
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), identity::testing::test_config(), mailer.clone());
    let (email, password) = ("ada@solaris.test", "correct horse battery staple");
    identity::testing::register_and_verify(&state.identity, &mailer, email, "ada", password).await;
    let ada = identity::testing::log_in(&state.identity, email, password).await;
    let adapter = NoticeSubjectsAdapter::new(
        RoomNames::new(db.clone()),
        ScreeningSubjects::new(db),
        state.profile.clone(),
        state.catalog.clone(),
    );
    (state, adapter, ada)
}

fn aftersun() -> SubjectFilm {
    SubjectFilm {
        id: FilmId(965_150),
        title: "Aftersun".into(),
        poster_path: Some("/aftersun.jpg".into()),
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn notice_subjects_adapter_reads_each_area(db: PgPool) {
    let (state, subjects, ada) = subjects_of(db.clone()).await;
    let room = state
        .chat
        .create_room(
            &ada,
            NewRoom {
                kind: RoomKind::Private,
                name: "Moda Night Owls".into(),
                description: None,
            },
        )
        .await
        .unwrap();
    let soon = OffsetDateTime::now_utc() + Duration::days(2);
    let night = state
        .screenings
        .create_night(
            &ada,
            NewMovieNight {
                room,
                title: Some("Rainy Sunday".into()),
                starts_at: soon,
                voting_deadline: soon - Duration::days(1),
            },
        )
        .await
        .unwrap()
        .id;
    let event = state
        .screenings
        .create_event(
            &ada,
            NewFilmEvent {
                room,
                film: FilmId(965_150),
                starts_at: soon,
                venue_name: "Kadıköy Sineması".into(),
                venue_address: "Bahariye Cd. 26".into(),
                festival_url: None,
                ticket_url: None,
                note: None,
            },
        )
        .await
        .unwrap()
        .id;
    let in_room = Subject {
        room: Some("Moda Night Owls".into()),
        ..Subject::default()
    };

    assert_eq!(
        subjects.subject(SubjectOf::Room(room)).await.unwrap(),
        in_room
    );
    let open = Subject {
        night_title: Some("Rainy Sunday".into()),
        ..in_room.clone()
    };
    assert_eq!(
        subjects
            .subject(SubjectOf::MovieNight(night))
            .await
            .unwrap(),
        open,
        "no winner yet"
    );
    sqlx::query(
        "UPDATE screenings.movie_nights
            SET state = 'scheduled', winner_film_id = 965150,
                winner_yes = 0, decision = 'pick',
                ends_at = starts_at + interval '2 hours'
          WHERE id = $1",
    )
    .bind(night.0)
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        subjects
            .subject(SubjectOf::MovieNight(night))
            .await
            .unwrap(),
        Subject {
            film: Some(aftersun()),
            ..open
        }
    );
    assert_eq!(
        subjects.subject(SubjectOf::FilmEvent(event)).await.unwrap(),
        Subject {
            film: Some(aftersun()),
            venue: Some("Kadıköy Sineması".into()),
            ..in_room
        }
    );
    let nobody = Uuid::now_v7();
    for unknown in [
        SubjectOf::Room(RoomId(nobody)),
        SubjectOf::MovieNight(MovieNightId(nobody)),
        SubjectOf::FilmEvent(FilmEventId(nobody)),
        SubjectOf::Review(nobody),
        SubjectOf::List(nobody),
    ] {
        assert_eq!(
            subjects.subject(unknown).await.unwrap(),
            Subject::default(),
            "{unknown:?}"
        );
    }
}

/// The lookups are profile's (`review_film`, `list_title`, BG-PROF-19); both names outlive the
/// removal the notice is about.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn notice_subjects_adapter_reads_reviews_and_lists(db: PgPool) {
    let (state, subjects, ada) = subjects_of(db).await;
    let entry = state
        .profile
        .log_film(
            ada.id,
            LogFilm {
                film: FilmId(965_150),
                watched_on: "2026-11-01".to_owned(),
                rating: None,
                rewatch: false,
            },
        )
        .await
        .unwrap();
    state
        .profile
        .write_review(ada.id, entry, "Reported.", false)
        .await
        .unwrap();
    let review = state.profile.diary(ada.id, None, None).await.unwrap()[0]
        .review
        .clone()
        .unwrap()
        .id;
    let list = state
        .profile
        .create_list(
            ada.id,
            ListTexts {
                title: "Rainy days".to_owned(),
                description: None,
            },
        )
        .await
        .unwrap();
    ProfileReviewSource::new(state.profile.review_source())
        .remove(review)
        .await
        .unwrap();
    ProfileListSource::new(state.profile.list_source())
        .remove(list)
        .await
        .unwrap();

    assert_eq!(
        subjects.subject(SubjectOf::Review(review)).await.unwrap(),
        Subject {
            film: Some(aftersun()),
            ..Subject::default()
        }
    );
    assert_eq!(
        subjects.subject(SubjectOf::List(list)).await.unwrap(),
        Subject {
            list_title: Some("Rainy days".into()),
            ..Subject::default()
        }
    );
}

/// BG-CHAT-01, BG-PROF-19: chat's photos are profile's photo versions, the lobby's value, under
/// the lobby's rule.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn profile_chat_photos_forwards_photo_versions(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), identity::testing::test_config(), mailer.clone());
    let ada = identity::testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        "correct horse battery staple",
    )
    .await;
    let bob = identity::testing::user(&db).await;
    let version = state
        .profile
        .set_photo(ada, &profile::photo_samples::png(64, 64, "x"))
        .await
        .unwrap();
    let photos = ProfileChatPhotos::new(state.profile.clone());

    let answer = chat::ChatPhotos::photo_versions(&photos, None, &[ada, bob])
        .await
        .unwrap();

    assert_eq!(answer, std::collections::HashMap::from([(ada, version)]));
    let lobby = state.profile.lobby(None, "ada").await.unwrap();
    assert_eq!(lobby.photo_version.as_ref(), answer.get(&ada));

    // Hidden from an anonymous viewer once suspended, as the lobby is.
    identity::testing::suspend(&db, ada).await;
    assert!(
        chat::ChatPhotos::photo_versions(&photos, None, &[ada])
            .await
            .unwrap()
            .is_empty()
    );
}

/// SR-20: `MetInChatOrMatches` answers moderation's `Encounters` from chat (a private
/// conversation, a shared room) and recommender (a match, a match request either way).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn encounters_come_from_chat_and_matches(db: PgPool) {
    use moderation::Encounters;
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), identity::testing::test_config(), mailer.clone());
    let mut users = Vec::new();
    for name in ["ada", "bob", "cem", "dan", "eve"] {
        users.push(
            identity::testing::register_and_verify(
                &state.identity,
                &mailer,
                &format!("{name}@solaris.test"),
                name,
                "correct horse battery staple",
            )
            .await,
        );
    }
    let [ada, bob, cem, dan, eve] = users[..] else {
        unreachable!()
    };
    chat::testing::conversation(&state.chat, ada, bob).await;
    chat::testing::room(&state.chat, RoomKind::Public, ada, &[cem]).await;
    sqlx::query(
        "INSERT INTO recommender.match_requests (requester_id, target_id, declined_at)
         VALUES ($1, $2, now())",
    )
    .bind(dan.0)
    .bind(ada.0)
    .execute(&db)
    .await
    .unwrap();
    let met = MetInChatOrMatches::new(
        chat::SharedRooms::new(db.clone()),
        state.recommender.match_lookup(),
    );

    for other in [bob, cem, dan] {
        assert!(met.have_met(ada, other).await.unwrap(), "{other:?}");
        assert!(met.have_met(other, ada).await.unwrap(), "both ways");
    }
    assert!(!met.have_met(ada, eve).await.unwrap());
    assert!(!met.have_met(bob, cem).await.unwrap());
}
