//! The blue tick in the lobby (FR-03.4, FR-07.1): `verified` follows identity's verified-account
//! state, which is public, so every visitor sees it; it goes away when the tick is revoked.

mod common;

use common::new_user;
use identity::{AccountType, ApplicationForm, VerificationService};
use kernel::{Actor, EventBus, Role, SessionId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

async fn username(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

fn actor(user: UserId, role: Role) -> Actor {
    Actor {
        id: user,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// An Admin who decides verification requests.
async fn admin(db: &PgPool) -> Actor {
    let user = new_user(db).await;
    identity::testing::set_role(db, user, Role::Admin).await;
    actor(user, Role::Admin)
}

/// Makes `user` verified the way the app does: they apply, an Admin approves.
async fn verify(verification: &VerificationService, admin: &Actor, user: UserId) {
    let form = ApplicationForm {
        account_type: AccountType::FilmClub,
        description: "Kadraj Film Club, weekly screenings since 2019.".into(),
        link: "https://kadraj.org".into(),
    };
    let application = verification
        .apply(&actor(user, Role::User), form)
        .await
        .unwrap();
    verification.approve(admin, application.id).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_lobby_shows_the_tick_of_a_verified_account_to_every_visitor(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let verification = VerificationService::new(db.clone());
    let admin = admin(&db).await;
    let club = new_user(&db).await;
    let name = username(&db, club).await;
    let visitor = actor(new_user(&db).await, Role::User);

    // A new account has no tick.
    assert!(!service.lobby(None, &name).await.unwrap().verified);

    verify(&verification, &admin, club).await;

    for viewer in [None, Some(&visitor), Some(&actor(club, Role::User))] {
        assert!(service.lobby(viewer, &name).await.unwrap().verified);
    }

    // Revoked: the tick is gone.
    verification
        .revoke(
            &admin,
            club,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();
    assert!(!service.lobby(None, &name).await.unwrap().verified);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_pending_application_gives_no_tick(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let verification = VerificationService::new(db.clone());
    let club = new_user(&db).await;
    let name = username(&db, club).await;

    verification
        .apply(
            &actor(club, Role::User),
            ApplicationForm {
                account_type: AccountType::Festival,
                description: "Istanbul short film festival, every spring.".into(),
                link: "https://festival.example".into(),
            },
        )
        .await
        .unwrap();

    assert!(!service.lobby(None, &name).await.unwrap().verified);
}

/// BG-PROF-02: the lobby names the tick's account type, for every visitor.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lobby_names_the_account_type_of_a_verified_owner(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let verification = VerificationService::new(db.clone());
    let admin = admin(&db).await;
    let club = new_user(&db).await;
    let name = username(&db, club).await;
    assert_eq!(service.lobby(None, &name).await.unwrap().account_type, None);

    verify(&verification, &admin, club).await;

    let visitor = actor(new_user(&db).await, Role::User);
    for viewer in [None, Some(&visitor)] {
        let lobby = service.lobby(viewer, &name).await.unwrap();
        assert!(lobby.verified);
        assert_eq!(lobby.account_type, Some(AccountType::FilmClub));
    }
}

/// BG-PROF-02: a revoked tick takes the account type with it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_revoked_tick_has_no_account_type(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let verification = VerificationService::new(db.clone());
    let admin = admin(&db).await;
    let club = new_user(&db).await;
    let name = username(&db, club).await;
    verify(&verification, &admin, club).await;
    assert_eq!(
        service.lobby(None, &name).await.unwrap().account_type,
        Some(AccountType::FilmClub)
    );

    verification
        .revoke(
            &admin,
            club,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();

    let lobby = service.lobby(None, &name).await.unwrap();
    assert!(!lobby.verified);
    assert_eq!(lobby.account_type, None);
}
