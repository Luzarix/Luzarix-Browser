use lb_catalog::records::Source;

use super::*;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let name = format!("lb-device-catalog-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        Folder(folder)
    }

    fn open(&self) -> DeviceCatalog {
        let (catalog, problems) = DeviceCatalog::open(self.0.clone()).expect("a catalogue");
        assert_eq!(problems, Vec::<String>::new());
        catalog
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A card nobody recorded.
fn card(id: &str) -> GpuSetRecord {
    let builtin = builtin::catalog().expect("the built-in catalogue");
    let mut set = builtin.gpu_sets.first().expect("a set").clone();
    set.id.0 = id.into();
    set.unmasked_renderer =
        "ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00005917) Direct3D11)".into();
    set.source = Source {
        origin: Origin::ThisComputer,
        reference: "a test".into(),
        collected_at: "2026-12-26".into(),
    };
    set
}

fn conditions(chrome: &str) -> Conditions {
    Conditions {
        adapters: vec![("Intel(R) UHD Graphics 620".into(), Some(128))],
        chrome: chrome.into(),
    }
}

#[test]
fn the_computer_s_card_stays_over_a_restart() {
    let folder = Folder::new("restart");
    let set = card("this-computer/one");
    let own = folder.open().set_own(&set, conditions("159"));
    assert_eq!(own.expect("kept"), set.reference());
    let again = folder.open();
    assert_eq!(again.current().own_gpu(), Some(&set));
    assert_eq!(again.read_on(), Some(conditions("159")));
    let mut same = set.clone();
    same.id.0 = "this-computer/two".into();
    let own = again.set_own(&same, conditions("160")).expect("kept");
    assert_eq!(own, set.reference(), "the same values, the same set");
    assert_eq!(folder.open().read_on(), Some(conditions("160")));
}

#[test]
fn a_profile_has_what_the_running_chrome_gives() {
    let folder = Folder::new("updated");
    let catalog = folder.open();
    let builtin = builtin::catalog().expect("the built-in catalogue");
    let of = |name: &str| builtin.gpu_sets.iter().find(|g| g.id.0.contains(name));
    let sister = of("gtx-1650-1f82").expect("a sister").reference();
    let engine = |version: &str| EngineVersion(version.into());
    assert_eq!(catalog.as_read(&sister, &engine("160.0.1.2")), None);
    // The next Chrome has an extension more, and the computer's card is read again.
    let mut read = builtin.gpu_sets.first().expect("the recorded card").clone();
    read.id.0 = "this-computer/next".into();
    read.webgl.extensions.push("EXT_of_the_next_chrome".into());
    let own = catalog.set_own(&read, conditions("160")).expect("kept");
    let now = catalog.as_read(&sister, &engine("160.0.1.2"));
    let now = now.expect("a card of the same architecture");
    assert_eq!(now.reference(), sister);
    assert!(now.unmasked_renderer.contains("GTX 1650"));
    assert_eq!(now.webgl, read.webgl);
    assert_eq!(catalog.as_read(&sister, &engine("159.0.1.2")), None);
    // Another card, one of another computer.
    let other = card("this-computer/other");
    let document = serde_json::to_vec(&other).expect("json");
    let carried = catalog.carry(&other.reference(), &document);
    carried.expect("kept");
    let of_other = catalog.as_read(&other.reference(), &engine("160.0.1.2"));
    assert_eq!(of_other, None);
    assert_eq!(own, read.reference());
}

#[test]
fn a_recorded_card_keeps_its_name() {
    let folder = Folder::new("recorded");
    let builtin = builtin::catalog().expect("the built-in catalogue");
    let recorded = builtin.gpu_sets.first().expect("a set");
    let mut read = recorded.clone();
    read.id.0 = "this-computer/one".into();
    let own = folder.open().set_own(&read, conditions("159"));
    assert_eq!(own.expect("kept"), recorded.reference());
    assert!(!folder.0.join("gpu_sets").exists());
}

#[test]
fn a_card_from_another_computer_serves_its_profile_only() {
    let folder = Folder::new("carried");
    let catalog = folder.open();
    let set = card("this-computer/one");
    let document = serde_json::to_vec(&set).expect("json");
    let other = card("this-computer/other").reference();
    assert!(
        catalog.carry(&other, &document).is_err(),
        "not the profile's"
    );
    assert!(catalog.carry(&set.reference(), b"{}").is_err());
    catalog.carry(&set.reference(), &document).expect("kept");
    let origin = |catalog: &DeviceCatalog| {
        let current = catalog.current();
        current.gpu(&set.reference()).map(|has| has.source.origin)
    };
    assert_eq!(origin(&catalog), Some(Origin::Carried));
    let again = folder.open();
    assert_eq!(origin(&again), Some(Origin::Carried));
    // The same computer after its data folder was made anew.
    again.set_own(&set, conditions("159")).expect("kept");
    assert_eq!(origin(&again), Some(Origin::ThisComputer));
    assert_eq!(origin(&folder.open()), Some(Origin::ThisComputer));
}

#[test]
fn a_broken_file_is_told_and_left_out() {
    let folder = Folder::new("broken");
    let sets = folder.0.join("gpu_sets");
    std::fs::create_dir_all(&sets).expect("a folder");
    std::fs::write(sets.join("one.json"), "{").expect("a file");
    let (catalog, problems) = DeviceCatalog::open(folder.0.clone()).expect("a catalogue");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(catalog.current().own_gpu().is_none());
}
