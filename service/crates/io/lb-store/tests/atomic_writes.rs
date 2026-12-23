//! Writers of one file in the same process do not stand in each other's way; a damaged file gives way to its previous
//! version.

mod support;

use lb_store::atomic_write::{is_json, previous_of, read_with_fallback, write_atomic, write_twice};
use support::scratch;

#[test]
fn many_writers_of_one_file_all_succeed_and_leave_one_whole_version() {
    let path = scratch("atomic-writers").join("state.json");
    let versions: Vec<Vec<u8>> = (0..40)
        .map(|n| format!("{{\"n\":{n}}}").into_bytes())
        .collect();
    std::thread::scope(|scope| {
        let workers: Vec<_> = versions
            .iter()
            .map(|bytes| {
                let path = path.clone();
                scope.spawn(move || {
                    for _ in 0..5 {
                        write_atomic(&path, bytes).expect("a write that is not in anyone's way");
                    }
                })
            })
            .collect();
        for worker in workers {
            worker.join().expect("writer");
        }
    });
    let kept = read_with_fallback(&path, is_json).expect("the file");
    assert!(versions.contains(&kept), "one writer's complete content");
}

#[test]
fn a_damaged_file_gives_way_to_its_previous_version() {
    let path = scratch("damaged").join("state.json");
    let read = || read_with_fallback(&path, is_json).expect("the file");
    write_atomic(&path, b"{\"n\":1}").expect("first");
    std::fs::write(&path, [0; 7]).expect("damage");
    assert_eq!(read(), b"{\"n\":1}", "written once is enough");
    write_atomic(&path, b"{\"n\":2}").expect("second");
    write_atomic(&path, b"{\"n\":3}").expect("third");
    std::fs::write(&path, [0; 7]).expect("damage");
    assert_eq!(read(), b"{\"n\":2}");
    assert_eq!(std::fs::read(&path).expect("put back"), b"{\"n\":2}");
    let damaged = path.with_file_name("state.json.damaged");
    assert_eq!(std::fs::read(damaged).expect("set aside"), [0; 7]);
    std::fs::remove_file(&path).expect("missing");
    assert_eq!(read(), b"{\"n\":2}", "a missing file too");
    assert!(previous_of(&path).exists());
}

#[test]
fn a_file_written_twice_loses_nothing_when_damaged() {
    let path = scratch("twice").join("secrets.bin");
    write_twice(&path, b"{\"n\":1}").expect("first");
    write_twice(&path, b"{\"n\":2}").expect("second");
    std::fs::write(&path, [0; 7]).expect("damage");
    assert_eq!(
        read_with_fallback(&path, is_json).expect("the file"),
        b"{\"n\":2}"
    );
}
