//! The access policy as a table (FR-02.4, FR-02.5, FR-02.6, FR-02.10; risk R-03; identity auth
//! spec §11.2): every scope × profile level × section level × relation × suspension, against
//! an oracle written here from the requirements, not from the code.
//!
//! Rules (spec §11.2, authz-policy):
//! 1. the owner always sees their own content;
//! 2. staff in the moderation and admin tools (`ensure_can_view_in_tools`) see the content of
//!    every existing user, whatever the privacy level, block or suspension;
//! 3. a suspended owner is hidden;
//! 4. a block in either direction hides;
//! 5. the stricter of the section's level and the profile's level: `public` everyone (guests
//!    too), `matches_only` mutual matches only, `private` nobody else.
//!
//! Staff browsing the site follow 3–5 like anyone (decision 6). Hidden is always `NotFound`.

use std::{collections::HashSet, sync::Arc};

use async_trait::async_trait;
use identity::{
    IdentityService, PrivacyLevel, RelationshipLookup, Scope,
    testing::{self, Matches, test_service},
};
use kernel::{Actor, AppError, Role, SessionId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

const LEVELS: [PrivacyLevel; 3] = [
    PrivacyLevel::Public,
    PrivacyLevel::MatchesOnly,
    PrivacyLevel::Private,
];

fn actor(id: UserId, role: Role) -> Actor {
    Actor {
        id,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// How the viewer stands to every owner of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Relation {
    Owner,
    Guest,
    Stranger,
    Match,
    /// The owner blocked the viewer.
    BlockedByOwner,
    /// The viewer blocked the owner.
    Blocker,
    /// Matched, and the owner blocked the viewer: the block wins.
    BlockedMatch,
    ModeratorBrowsing,
    AdminBrowsing,
    /// A moderator matched with the owner, browsing: like any match.
    MatchedModeratorBrowsing,
    /// A moderator the owner blocked (only used in tools).
    BlockedModerator,
}

impl Relation {
    fn matched(self) -> bool {
        matches!(
            self,
            Relation::Match | Relation::BlockedMatch | Relation::MatchedModeratorBrowsing
        )
    }

    fn blocked(self) -> bool {
        matches!(
            self,
            Relation::BlockedByOwner
                | Relation::Blocker
                | Relation::BlockedMatch
                | Relation::BlockedModerator
        )
    }

    fn staff(self) -> bool {
        matches!(
            self,
            Relation::ModeratorBrowsing
                | Relation::AdminBrowsing
                | Relation::MatchedModeratorBrowsing
                | Relation::BlockedModerator
        )
    }
}

/// How strict a level is, for the oracle (independent of the code's ordering).
fn strictness(level: PrivacyLevel) -> u8 {
    match level {
        PrivacyLevel::Public => 0,
        PrivacyLevel::MatchesOnly => 1,
        PrivacyLevel::Private => 2,
    }
}

#[derive(Debug, Clone, Copy)]
struct Owner {
    id: UserId,
    profile: PrivacyLevel,
    section: PrivacyLevel,
    suspended: bool,
}

/// The oracle for browsing (`ensure_can_view`, `visible_owners`).
fn may_browse(relation: Relation, owner: &Owner, scope: Scope) -> bool {
    if relation == Relation::Owner {
        return true;
    }
    if owner.suspended || relation.blocked() {
        return false;
    }
    let level = if scope == Scope::Profile {
        owner.profile
    } else if strictness(owner.section) >= strictness(owner.profile) {
        owner.section
    } else {
        owner.profile
    };
    match level {
        PrivacyLevel::Public => true,
        PrivacyLevel::MatchesOnly => relation.matched(),
        PrivacyLevel::Private => false,
    }
}

/// The oracle for the tools (`ensure_can_view_in_tools`).
fn may_see_in_tools(relation: Relation, owner: &Owner, scope: Scope) -> bool {
    relation.staff() || may_browse(relation, owner, scope)
}

struct Table {
    svc: IdentityService,
    owners: Vec<Owner>,
    viewers: Vec<(Relation, Option<Actor>)>,
}

/// 18 owners (profile level × section level × suspended), every section but `Profile` at the
/// section level, and one viewer per relation standing the same way to every owner.
async fn table(db: &PgPool) -> Table {
    let svc = test_service(db.clone()).0;
    let matches = Matches::default();
    svc.bind_relationships(Arc::new(matches.clone()));

    let mut viewers = Vec::new();
    for (relation, role) in [
        (Relation::Guest, Role::User),
        (Relation::Stranger, Role::User),
        (Relation::Match, Role::User),
        (Relation::BlockedByOwner, Role::User),
        (Relation::Blocker, Role::User),
        (Relation::BlockedMatch, Role::User),
        (Relation::ModeratorBrowsing, Role::Moderator),
        (Relation::AdminBrowsing, Role::Admin),
        (Relation::MatchedModeratorBrowsing, Role::Moderator),
        (Relation::BlockedModerator, Role::Moderator),
    ] {
        let viewer = if relation == Relation::Guest {
            None
        } else {
            Some(actor(testing::user(db).await, role))
        };
        viewers.push((relation, viewer));
    }

    let mut owners = Vec::new();
    for profile in LEVELS {
        for section in LEVELS {
            for suspended in [false, true] {
                let id = testing::user(db).await;
                testing::set_privacy(db, id, Scope::Profile, profile).await;
                for scope in Scope::ALL.into_iter().filter(|s| *s != Scope::Profile) {
                    testing::set_privacy(db, id, scope, section).await;
                }
                if suspended {
                    testing::suspend(db, id).await;
                }
                for (relation, viewer) in &viewers {
                    let Some(viewer) = viewer else { continue };
                    if relation.matched() {
                        matches.add(viewer.id, id);
                    }
                    match relation {
                        Relation::BlockedByOwner
                        | Relation::BlockedMatch
                        | Relation::BlockedModerator => {
                            testing::block(db, id, viewer.id).await;
                        }
                        Relation::Blocker => testing::block(db, viewer.id, id).await,
                        _ => {}
                    }
                }
                owners.push(Owner {
                    id,
                    profile,
                    section,
                    suspended,
                });
            }
        }
    }
    Table {
        svc,
        owners,
        viewers,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_policy_table(db: PgPool) {
    let t = table(&db).await;
    let policy = t.svc.policy();
    let mut checked = 0;
    for owner in &t.owners {
        for scope in Scope::ALL {
            let own = actor(owner.id, Role::User);
            let mut cases: Vec<(Relation, Option<&Actor>)> = vec![(Relation::Owner, Some(&own))];
            cases.extend(t.viewers.iter().map(|(r, a)| (*r, a.as_ref())));
            for (relation, viewer) in cases {
                let expected = may_browse(relation, owner, scope);
                let result = policy.ensure_can_view(viewer, owner.id, scope).await;
                assert_eq!(
                    result.is_ok(),
                    expected,
                    "browse: {relation:?} → {owner:?} in {scope:?}: {result:?}"
                );
                if !expected {
                    assert!(
                        matches!(result, Err(AppError::NotFound)),
                        "hidden is NotFound, never Forbidden: {result:?}"
                    );
                }
                if let Some(viewer) = viewer {
                    let expected = may_see_in_tools(relation, owner, scope);
                    let result = policy
                        .ensure_can_view_in_tools(viewer, owner.id, scope)
                        .await;
                    assert_eq!(
                        result.is_ok(),
                        expected,
                        "tools: {relation:?} → {owner:?} in {scope:?}: {result:?}"
                    );
                    if !expected {
                        assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
                    }
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 18 * 6 * 11);
}

/// The batch form agrees with the single check, for every viewer and scope; duplicates and
/// unknown ids in `owners` do no harm.
#[sqlx::test(migrations = "../../db/migrations")]
async fn visible_owners_matches_ensure_can_view(db: PgPool) {
    let t = table(&db).await;
    let policy = t.svc.policy();
    let mut owners: Vec<UserId> = t.owners.iter().map(|o| o.id).collect();
    owners.push(owners[0]);
    owners.push(UserId(Uuid::now_v7()));
    for scope in Scope::ALL {
        for (relation, viewer) in &t.viewers {
            let expected: HashSet<UserId> = t
                .owners
                .iter()
                .filter(|o| may_browse(*relation, o, scope))
                .map(|o| o.id)
                .collect();
            let seen = policy
                .visible_owners(viewer.as_ref(), &owners, scope)
                .await
                .unwrap();
            assert_eq!(seen, expected, "{relation:?} in {scope:?}");
        }
    }
}

/// An owner that does not exist is `NotFound` everywhere, the tools included.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_owner_is_not_found_even_in_tools(db: PgPool) {
    let svc = test_service(db.clone()).0;
    let policy = svc.policy();
    let ghost = UserId(Uuid::now_v7());
    let admin = actor(testing::user(&db).await, Role::Admin);
    for scope in Scope::ALL {
        assert!(matches!(
            policy.ensure_can_view(Some(&admin), ghost, scope).await,
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            policy.ensure_can_view_in_tools(&admin, ghost, scope).await,
            Err(AppError::NotFound)
        ));
    }
}

/// Until `services/api` binds recommender's lookup, `matches_only` behaves like `private`
/// (spec §11.2: fails closed); the owner still sees their own.
#[sqlx::test(migrations = "../../db/migrations")]
async fn matches_only_fails_closed_without_a_lookup(db: PgPool) {
    let svc = test_service(db.clone()).0;
    let owner = testing::user(&db).await;
    let viewer = actor(testing::user(&db).await, Role::User);
    testing::set_privacy(&db, owner, Scope::Diary, PrivacyLevel::MatchesOnly).await;
    let policy = svc.policy();

    assert!(matches!(
        policy
            .ensure_can_view(Some(&viewer), owner, Scope::Diary)
            .await,
        Err(AppError::NotFound)
    ));
    policy
        .ensure_can_view(Some(&viewer), owner, Scope::Reviews)
        .await
        .unwrap();
    policy
        .ensure_can_view(Some(&actor(owner, Role::User)), owner, Scope::Diary)
        .await
        .unwrap();
}

/// The lookup is bound once (`services/api` at startup) and every clone of the service, made
/// before or after, uses it; a second binding is ignored.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_lookup_is_bound_once_for_every_clone(db: PgPool) {
    let svc = test_service(db.clone()).0;
    let earlier_clone = svc.clone();
    let owner = testing::user(&db).await;
    let viewer = actor(testing::user(&db).await, Role::User);
    testing::set_privacy(&db, owner, Scope::Profile, PrivacyLevel::MatchesOnly).await;
    let matches = Matches::default();
    matches.add(owner, viewer.id);

    svc.bind_relationships(Arc::new(matches));
    svc.bind_relationships(Arc::new(Matches::default()));

    earlier_clone
        .policy()
        .ensure_can_view(Some(&viewer), owner, Scope::Profile)
        .await
        .unwrap();
}

struct BrokenLookup;

#[async_trait]
impl RelationshipLookup for BrokenLookup {
    async fn are_matched(&self, _: UserId, _: UserId) -> Result<bool, AppError> {
        Err(AppError::internal("the match store is down"))
    }
}

/// A failing match lookup is an error, never a "yes": nothing `matches_only` becomes visible.
/// Owners that need no lookup are not affected.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failing_match_lookup_hides_nothing_more(db: PgPool) {
    let svc = test_service(db.clone()).0;
    svc.bind_relationships(Arc::new(BrokenLookup));
    let open = testing::user(&db).await;
    let closed = testing::user(&db).await;
    testing::set_privacy(&db, closed, Scope::Lists, PrivacyLevel::MatchesOnly).await;
    let viewer = actor(testing::user(&db).await, Role::User);
    let policy = svc.policy();

    policy
        .ensure_can_view(Some(&viewer), open, Scope::Lists)
        .await
        .unwrap();
    assert!(
        policy
            .ensure_can_view(Some(&viewer), closed, Scope::Lists)
            .await
            .is_err()
    );
    assert!(
        policy
            .visible_owners(Some(&viewer), &[open, closed], Scope::Lists)
            .await
            .is_err()
    );
    // A guest never matches, so no lookup is needed.
    assert_eq!(
        policy
            .visible_owners(None, &[open, closed], Scope::Lists)
            .await
            .unwrap(),
        HashSet::from([open])
    );
}
