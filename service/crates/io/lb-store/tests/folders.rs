//! Folders: names without case, what a change does to the file, a damaged file, the folders of the profile index.

mod support;

use lb_profile_schema::profile::{FolderName, ProfileColor};
use lb_store::folders::{FolderRecord, FolderStore};
use lb_store::profiles::ProfileStore;
use lb_store::profiles::index::ListQuery;
use lb_store::{StoreError, StoreLayout};
use support::{profile, scratch};

fn names(store: &FolderStore) -> Vec<String> {
    store.all().into_iter().map(|folder| folder.name).collect()
}

#[test]
fn folders_are_made_renamed_coloured_and_removed() {
    let layout = StoreLayout::new(scratch("folders"));
    let (store, problem) = FolderStore::open(&layout);
    assert_eq!((names(&store), problem), (Vec::new(), None));
    store.create(FolderRecord::named(" Shops ")).expect("made");
    let taken = store.create(FolderRecord::named("SHOPS"));
    assert!(matches!(taken, Err(StoreError::Conflict(_))), "{taken:?}");
    assert!(store.keep(["shops", "Banks", "banks"]).expect("kept"));
    assert!(!store.keep(["BANKS"]).expect("there already"));
    let taken = store.rename("Shops", "banks");
    assert!(matches!(taken, Err(StoreError::Conflict(_))), "{taken:?}");
    store
        .set_color("shops", Some(ProfileColor::Teal))
        .expect("coloured");
    let renamed = store.rename("shops", "Стор 1").expect("renamed");
    assert_eq!(
        renamed.color,
        Some(ProfileColor::Teal),
        "it keeps its colour"
    );
    store
        .rename("стор 1", "СТОР 1")
        .expect("only the case changes");
    let (reopened, _) = FolderStore::open(&layout);
    assert_eq!(names(&reopened), ["СТОР 1", "Banks"]);
    assert_eq!(
        reopened.find("стор 1"),
        Some(FolderRecord {
            name: "СТОР 1".into(),
            ..renamed
        })
    );
    reopened.remove("banks").expect("removed");
    let gone = reopened.remove("banks");
    assert!(matches!(gone, Err(StoreError::NotFound(_))), "{gone:?}");
    assert_eq!(names(&reopened), ["СТОР 1"]);
}

#[test]
fn a_file_nobody_can_read_is_told() {
    let layout = StoreLayout::new(scratch("folders-damaged"));
    std::fs::write(layout.folders(), b"{ not json").expect("damaged");
    let (store, problem) = FolderStore::open(&layout);
    assert!(problem.is_some_and(|problem| problem.contains("folders.json")));
    store.keep(["Shops"]).expect("a change stores a whole file");
    let (reopened, problem) = FolderStore::open(&layout);
    assert_eq!(
        (names(&reopened), problem),
        (vec!["Shops".to_string()], None)
    );
}

#[test]
fn the_index_finds_the_profiles_of_a_folder_in_any_spelling() {
    let (store, _) = ProfileStore::open(StoreLayout::new(scratch("folder-index"))).expect("open");
    let mut ids = Vec::new();
    for (name, folder) in [
        ("A", Some("Shops")),
        ("B", Some("shops")),
        ("C", Some("Banks")),
        ("D", None),
    ] {
        let mut one = profile(name);
        one.folder = folder.map(|folder| FolderName(folder.into()));
        store.create(&one).expect("create");
        ids.push(one.id);
    }
    let counts = store.folder_counts();
    assert_eq!(counts.len(), 2);
    assert_eq!((counts["shops"].1, counts["banks"].1), (2, 1));
    let mut found = store.in_folder("SHOPS");
    found.sort_unstable();
    let mut both = vec![ids[0], ids[1]];
    both.sort_unstable();
    assert_eq!(found, both);
    let query = ListQuery {
        folder: Some("SHOPS ".into()),
        limit: 10,
        ..ListQuery::default()
    };
    assert_eq!(store.list(&query).total, 2);
}
