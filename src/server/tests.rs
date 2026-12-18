use super::*;

#[test]
fn installer_order_includes_previews_and_skips_yulang2_and_drafts() {
    let releases = br#"[
        {"draft":true, "tag_name":"v1.0.0"},
        {"draft":false, "tag_name":"v0.1.0-alpha.42"},
        {"draft":false, "tag_name":"v0.2.0-preview.3"},
        {"draft":false, "tag_name":"v0.2.0-preview.2"}
    ]"#;
    assert_eq!(version(releases).unwrap(), "0.2.0-preview.3");
    assert!(version(br#"[{"draft":false,"tag_name":"v0.2/../../bad"}]"#).is_err());
    assert!(version(b"[]").is_err());
    assert!(version(b"not a release list").is_err());
}

#[test]
fn only_download_for_supported_platforms() {
    for platform in [
        (Os::Linux, Architecture::X8664),
        (Os::Mac, Architecture::X8664),
        (Os::Mac, Architecture::Aarch64),
        (Os::Windows, Architecture::X8664),
    ] {
        target(platform).unwrap();
    }
    assert!(target((Os::Linux, Architecture::Aarch64)).is_err());
}

#[test]
fn throttle_checks_keep_the_working_server_and_recover() {
    let dir = std::env::temp_dir().join(format!(
        "yulang-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let cache = Cache {
        root: &dir,
        target: "x86_64-unknown-linux-gnu",
    };
    let first = || Ok("0.2.0-preview.2".into());
    let next = || Ok("0.2.0-preview.3".into());
    let no_check = || panic!("unexpected network request");
    let old = cache
        .get(10, first, |_| Ok(b"old".to_vec()), |_| Ok(()))
        .unwrap();
    assert_eq!(
        old,
        cache
            .get(9 + DAY, no_check, |_| panic!(), |_| panic!())
            .unwrap()
    );
    assert_eq!(
        old,
        cache
            .get(10 + DAY, first, |_| panic!(), |_| panic!())
            .unwrap()
    );
    assert_eq!(
        old,
        cache
            .get(
                10 + 2 * DAY,
                || Err("offline".into()),
                |_| panic!(),
                |_| panic!()
            )
            .unwrap()
    );
    assert_eq!(
        old,
        cache
            .get(11 + 2 * DAY, no_check, |_| panic!(), |_| panic!())
            .unwrap()
    );
    assert_eq!(
        old,
        cache
            .get(
                10 + 3 * DAY,
                next,
                |_| Err("bad checksum".into()),
                |_| panic!()
            )
            .unwrap()
    );
    assert_eq!(
        old,
        cache
            .get(
                10 + 4 * DAY,
                next,
                |_| Ok(b"new".to_vec()),
                |_| Err("permissions".into())
            )
            .unwrap()
    );
    assert_eq!(fs::read(&old).unwrap(), b"old");
    let new = cache
        .get(10 + 5 * DAY, next, |_| Ok(b"new".to_vec()), |_| Ok(()))
        .unwrap();
    assert_eq!(fs::read(&new).unwrap(), b"new");
    assert_eq!(cache.current().unwrap().version, "0.2.0-preview.3");
    fs::write(&new, b"changed").unwrap();
    assert!(cache
        .get(
            11 + 5 * DAY,
            || Err("offline".into()),
            |_| panic!(),
            |_| panic!()
        )
        .is_err());
    fs::remove_dir_all(dir).unwrap();
}
