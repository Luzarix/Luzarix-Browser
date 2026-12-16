//! Writers of one file in the same process do not stand in each other's way.

mod support;

use lb_store::atomic_write::{read_with_fallback, write_atomic};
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
    let kept = read_with_fallback(&path).expect("the file");
    assert!(versions.contains(&kept), "one writer's complete content");
}
