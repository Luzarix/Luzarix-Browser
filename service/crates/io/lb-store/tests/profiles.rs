//! Profiles: create, read, update with revisions, names, delete, lists with filters and paging, crash safety.

mod support;

use std::io;
use std::time::{Duration, Instant};

use lb_profile_schema::profile::Tag;
use lb_store::StoreError;
use lb_store::StoreLayout;
use lb_store::atomic_write::{WriteStage, write_atomic, write_atomic_observed};
use lb_store::profiles::ProfileStore;
use lb_store::profiles::index::{ListQuery, ProfileIndex, ProfileRow};
use support::{profile, scratch};

#[test]
fn create_get_update_delete() {
    let layout = StoreLayout::new(scratch("crud"));
    let (store, problems) = ProfileStore::open(layout.clone()).expect("open");
    assert!(problems.is_empty());
    let shop = profile("Shop-EU-014");
    store.create(&shop).expect("create");
    assert!(matches!(
        store.create(&profile("shop-eu-014")),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(store.resolve("SHOP-eu-014").expect("by name"), shop.id);
    assert_eq!(
        store.resolve(&shop.id.0.to_string()).expect("by id"),
        shop.id
    );
    let updated = store
        .update(&shop.id, Some(0), |p| p.notes = "edited".into())
        .expect("update");
    assert_eq!(updated.revision, 1);
    assert!(matches!(
        store.update(&shop.id, Some(0), |_| {}),
        Err(StoreError::StaleRevision { .. })
    ));
    let (stored, state) = store.get(&shop.id).expect("get");
    assert_eq!(
        (stored.notes.as_str(), state.profile_id),
        ("edited", shop.id)
    );
    let (reopened, _) = ProfileStore::open(layout.clone()).expect("reopen");
    assert_eq!(reopened.len(), 1);
    std::fs::create_dir_all(layout.host_data(&shop.id).join("Default")).expect("host folder");
    reopened.delete(&shop.id).expect("delete");
    assert!(matches!(
        reopened.get(&shop.id),
        Err(StoreError::NotFound(_))
    ));
    assert!(!layout.host_data(&shop.id).exists());
}

#[test]
fn a_crash_before_the_rename_leaves_the_old_profile() {
    let layout = StoreLayout::new(scratch("crash"));
    let (store, _) = ProfileStore::open(layout.clone()).expect("open");
    let shop = profile("Crash-Test");
    store.create(&shop).expect("create");
    let path = layout.profile_file(&shop.id);
    for stage in [WriteStage::TemporaryWritten, WriteStage::PreviousSaved] {
        let result = write_atomic_observed(&path, b"{ half written", |at| {
            if at == stage {
                Err(io::Error::other("crash"))
            } else {
                Ok(())
            }
        });
        assert!(result.is_err());
        let (reopened, problems) = ProfileStore::open(layout.clone()).expect("reopen");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(
            reopened.get(&shop.id).expect("still readable").0.name.0,
            "Crash-Test"
        );
    }
    write_atomic(&path, &std::fs::read(&path).expect("current")).expect("rewrite");
    assert!(lb_store::atomic_write::previous_of(&path).exists());
}

fn row(index: usize) -> ProfileRow {
    let mut example = profile(&format!("Profile-{index:05}"));
    if index.is_multiple_of(10) {
        example.tags.push(Tag("eu".into()));
    }
    ProfileRow::of(&example)
}

#[test]
fn ten_thousand_profiles_list_within_budget_with_paging() {
    let mut index = ProfileIndex::default();
    for number in 0..10_000 {
        index.insert(row(number));
    }
    // The best of five runs: the budget is for the work, not for a busy computer's scheduling.
    let mut fastest = Duration::MAX;
    let mut pages = None;
    for _ in 0..5 {
        let started = Instant::now();
        let mut query = ListQuery {
            tags: vec!["eu".into()],
            limit: 100,
            ..ListQuery::default()
        };
        let first = index.list(&query);
        query.after = first.next.clone();
        let second = index.list(&query);
        let all = index.list(&ListQuery {
            limit: 1000,
            ..ListQuery::default()
        });
        fastest = fastest.min(started.elapsed());
        pages = Some((first, second, all));
    }
    assert!(fastest.as_millis() < 200, "{fastest:?}");
    let (first, second, all) = pages.expect("five runs");
    assert_eq!(
        (first.total, first.rows.len(), second.rows.len()),
        (1000, 100, 100)
    );
    assert!(first.rows.last().expect("row").name < second.rows[0].name);
    assert_eq!(all.total, 10_000);
    assert_eq!(all.rows[0].name, "Profile-00000");
}

#[test]
fn search_labels_and_folders_filter() {
    let mut index = ProfileIndex::default();
    let mut a = profile("Alpha");
    a.notes = "warm-up account".into();
    a.labels.insert(
        lb_profile_schema::profile::LabelKey("team".into()),
        lb_profile_schema::profile::LabelValue("eu".into()),
    );
    let b = profile("Beta");
    index.insert(ProfileRow::of(&a));
    index.insert(ProfileRow::of(&b));
    let by_note = index.list(&ListQuery {
        search: Some("WARM".into()),
        limit: 10,
        ..ListQuery::default()
    });
    assert_eq!(by_note.rows.len(), 1);
    let mut labels = std::collections::BTreeMap::new();
    labels.insert("team".to_string(), "eu".to_string());
    assert_eq!(
        index
            .list(&ListQuery {
                labels,
                limit: 10,
                ..ListQuery::default()
            })
            .total,
        1
    );
    assert_eq!(index.find_name("beta"), Some(b.id));
}
