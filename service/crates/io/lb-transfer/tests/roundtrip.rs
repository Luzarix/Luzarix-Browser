//! Export → preview → unpack into another data folder: the same passport and state bytes, data files byte for byte
//! (a SQLite with free pages compacted, every row kept), caches, local and unmapped files left out.

mod common;

use common::{PROFILE_ID, identity, request, rows, scratch, sender_profile};
use lb_diag::Secret;
use lb_transfer::TransferProblem;
use lb_transfer::crypto::encryption::Protect;

#[test]
fn a_profile_travels_byte_for_byte() {
    let root = scratch("roundtrip");
    let source = sender_profile(&root.join("sender"));
    let (sender, recipient) = (identity(1), identity(2));
    let file = root.join("shop.lbprofile");
    let protect = Protect::Recipients(vec![recipient.recipient_code()]);
    let outcome = lb_transfer::export::export(
        &request(&file, protect, &root.join("scratch")),
        &[source],
        &sender,
        |_, _| {},
    )
    .expect("export");
    assert_eq!(outcome.unmapped, ["Default/Something New"]);
    assert_eq!(outcome.compacted, 1, "only the database with free pages");
    assert!(
        !root.join("scratch").exists(),
        "the scratch folder is removed"
    );
    let (opened, profiles) =
        lb_transfer::import::preview(&file, &recipient, None).expect("preview");
    assert_eq!(opened.signer, sender.public_key());
    assert_eq!(opened.file_size, outcome.size);
    assert!(profiles[0].sites.contains_key("web.example.com"));
    assert!(
        !profiles[0].sites.contains_key("mail.example.org"),
        "an excluded site stays home"
    );
    let staging = root.join("recipient/profiles/.import-1");
    let (_, staged) =
        lb_transfer::import::unpack(&file, &recipient, None, &staging, |_, _| ()).expect("unpack");
    let profile = &staged[0];
    assert_eq!(profile.profile.id.0.to_string(), PROFILE_ID);
    assert_eq!(profile.key.expose(), &[42; 32]);
    assert!(profile.proxy_json.is_some());
    let card = profile.gpu_set_json.as_deref().unwrap_or_default();
    assert!(
        card.ends_with(b"00c0ffee\"}"),
        "the card's record comes along"
    );
    compare(&root.join("sender"), &profile.folder);
}

fn compare(sender: &std::path::Path, staged: &std::path::Path) {
    let same = |relative: &str| {
        let a = std::fs::read(sender.join("user-data").join(relative)).expect("sender file");
        let b = std::fs::read(staged.join("user-data").join(relative))
            .unwrap_or_else(|_| panic!("{relative} missing"));
        assert_eq!(a, b, "{relative} differs");
    };
    for relative in [
        "Default/Preferences",
        "Default/Local Storage/leveldb/000003.log",
        "Default/Login Data",
        "Default/IndexedDB/https_web.example.com_0.indexeddb.leveldb/000005.ldb",
        "Default/Sessions/Session_13377734612000000",
    ] {
        same(relative);
    }
    let cookies = |root: &std::path::Path| root.join("user-data/Default/Network/Cookies");
    assert_eq!(
        rows(&cookies(sender)),
        rows(&cookies(staged)),
        "every cookie row kept"
    );
    assert!(
        std::fs::metadata(cookies(staged)).expect("cookies").len()
            < std::fs::metadata(cookies(sender)).expect("cookies").len()
    );
    for absent in [
        "Default/Cache/Cache_Data/f_000001",
        "lockfile",
        "Crashpad/reports/x.dmp",
        "Default/Something New",
        "Default/Local Storage/leveldb/LOCK",
        "Default/IndexedDB/https_mail.example.org_0.indexeddb.leveldb/000007.ldb",
    ] {
        assert!(
            !staged.join("user-data").join(absent).exists(),
            "{absent} must not travel"
        );
    }
    assert!(staged.join("profile.json").exists() && staged.join("state.json").exists());
    assert!(
        !staged.join("key").exists(),
        "the key never lands on disk unprotected"
    );
}

#[test]
fn only_the_recipient_or_the_password_opens_the_file() {
    let root = scratch("recipients");
    let source = sender_profile(&root.join("sender"));
    let (sender, recipient, stranger) = (identity(1), identity(2), identity(3));
    let file = root.join("shop.lbprofile");
    let protect = Protect::Recipients(vec![recipient.recipient_code()]);
    lb_transfer::export::export(
        &request(&file, protect, &root.join("scratch")),
        &[source],
        &sender,
        |_, _| {},
    )
    .expect("export");
    let refused = lb_transfer::import::preview(&file, &stranger, None).expect_err("stranger");
    assert_eq!(refused.problem, TransferProblem::NotForThisManager);
    let source = sender_profile(&root.join("sender-2"));
    let protect = Protect::Password {
        passphrase: Secret::new("correct horse battery".into()),
        work_factor: Some(10),
    };
    let locked = root.join("locked.lbprofile");
    lb_transfer::export::export(
        &request(&locked, protect, &root.join("scratch")),
        &[source],
        &sender,
        |_, _| {},
    )
    .expect("export");
    let none = lb_transfer::import::preview(&locked, &stranger, None).expect_err("no password");
    assert_eq!(none.problem, TransferProblem::Password);
    let wrong = lb_transfer::import::preview(
        &locked,
        &stranger,
        Some(&Secret::new("wrong password!".into())),
    )
    .expect_err("wrong");
    assert_eq!(wrong.problem, TransferProblem::Password);
    lb_transfer::import::preview(
        &locked,
        &stranger,
        Some(&Secret::new("correct horse battery".into())),
    )
    .expect("opens");
}

#[test]
fn the_fingerprint_template_round_trips() {
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/reference/examples");
    let bytes = std::fs::read(examples.join("profile-windows11-desktop.json")).expect("profile");
    let profile: lb_profile_schema::Profile = serde_json::from_slice(&bytes).expect("lbp/1");
    let template = lb_transfer::template::of_profile(&profile);
    let text = lb_transfer::template::encode(&template);
    assert!(
        text.starts_with("lbm1:") && text.len() < 16 << 10,
        "{} bytes",
        text.len()
    );
    assert_eq!(
        lb_transfer::template::decode(&text).expect("decodes"),
        template
    );
    assert!(lb_transfer::template::decode("lbm1:!!").is_err());
}

#[test]
fn an_exact_copy_carries_the_caches() {
    let root = scratch("exact");
    let source = sender_profile(&root.join("sender"));
    let (sender, recipient) = (identity(1), identity(2));
    let file = root.join("exact.lbprofile");
    let protect = Protect::Recipients(vec![recipient.recipient_code()]);
    let mut exact = request(&file, protect, &root.join("scratch"));
    exact.include.caches = true;
    lb_transfer::export::export(&exact, &[source], &sender, |_, _| {}).expect("export");
    let staging = root.join("recipient/profiles/.import-1");
    let (_, staged) =
        lb_transfer::import::unpack(&file, &recipient, None, &staging, |_, _| ()).expect("unpack");
    let cache = staged[0]
        .folder
        .join("user-data/Default/Cache/Cache_Data/f_000001");
    assert_eq!(
        std::fs::read(cache).expect("cache travels"),
        b"http cache entry\n"
    );
    assert!(
        !staged[0].folder.join("user-data/lockfile").exists(),
        "local files never travel"
    );
}
