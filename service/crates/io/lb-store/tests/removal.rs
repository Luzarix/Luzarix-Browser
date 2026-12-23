//! Removing profiles while something still has their files open, and after a removal or a replacement broke off.

mod support;

use std::time::Duration;

use lb_store::StoreLayout;
use lb_store::profiles::ProfileStore;
use support::{profile, scratch};

#[test]
fn a_removal_waits_until_the_files_are_let_go() {
    let layout = StoreLayout::new(scratch("removal-held"));
    let (store, _) = ProfileStore::open(layout.clone()).expect("open");
    let shop = profile("held");
    store.create(&shop).expect("create");
    let file = std::fs::File::open(layout.profile_file(&shop.id)).expect("a file of the profile");
    let holder = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        drop(file);
    });
    store.delete(&shop.id).expect("delete");
    holder.join().expect("holder");
    assert!(store.get(&shop.id).is_err());
    let (reopened, problems) = ProfileStore::open(layout).expect("reopen");
    assert_eq!((reopened.len(), problems.len()), (0, 0));
}

#[test]
fn what_broke_off_is_finished_at_the_next_start() {
    let layout = StoreLayout::new(scratch("removal-broke-off"));
    let (store, _) = ProfileStore::open(layout.clone()).expect("open");
    let (removed, replaced) = (profile("removed"), profile("replaced"));
    for one in [&removed, &replaced] {
        store.create(one).expect("create");
    }
    let leftover = |id: &lb_profile_schema::ProfileId, suffix: &str| {
        let folder = layout.profile(id);
        let left = folder.with_file_name(format!("{}{suffix}", id.0));
        std::fs::rename(folder, &left).expect("rename");
        left
    };
    let removing = leftover(&removed.id, ".removing");
    leftover(&replaced.id, ".replaced");
    let (reopened, problems) = ProfileStore::open(layout.clone()).expect("reopen");
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(reopened.len(), 1, "the replaced profile is back");
    assert_eq!(
        reopened.get(&replaced.id).expect("whole").0.name.0,
        "replaced"
    );
    for _ in 0..50 {
        if !removing.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the removed profile is still there");
}
