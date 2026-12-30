//! What the page can say of the firmwares that an owner can choose, before and after GitHub answered.
#![allow(clippy::unwrap_used)]

use inkswitch_web::{models, releases, Check, Lists};

fn lists() -> Lists {
    let model = models().unwrap().into_iter().find(|m| m.works).unwrap();
    Lists::new(&model.brand, &model.name).unwrap()
}

#[test]
fn each_firmware_has_a_page_to_go_to_also_without_an_answer() {
    let lists = lists();
    let names = lists.names();
    assert!(!names.is_empty() && releases().unwrap().iter().all(|f| names.contains(&f.name)));
    for name in &names {
        assert!(lists.page(name).unwrap().starts_with("https://"), "{name}");
        assert_eq!(lists.newest(name), None, "{name}");
    }
    assert_eq!((lists.page("Nobody's"), lists.newest("Nobody's")), (None, None));
}

#[test]
fn the_newest_file_has_a_version_a_size_and_an_address() {
    let mut lists = lists();
    let data = include_str!("../../../profiles/releases.toml");
    for repository in lists.wanted() {
        // The pattern for this model, from the data: no firmware is named here.
        let line = data.lines().skip_while(|l| !l.contains(&repository)).find(|l| l.starts_with("files")).unwrap();
        let file = |version: &str| line.split('"').nth(3).unwrap().replace('*', version);
        lists.came(&repository);
        lists.add(&repository, "v9.1", &file("v9.1"), 5_000_000.0, &format!("sha256:{}", "aa".repeat(32)));
        lists.add(&repository, "v9.2rc", &file("v9.2rc"), 1.0, &format!("sha256:{}", "bb".repeat(32)));
        let name = lists
            .names()
            .into_iter()
            .find(|name| lists.newest(name).is_some_and(|n| n.address.unwrap().contains(&repository)));
        let name = name.unwrap();
        let newest = lists.newest(&name).unwrap();
        assert_eq!((newest.version.as_str(), newest.size), ("9.1", 5_000_000.0));
        assert_eq!(
            newest.address.unwrap(),
            format!("https://github.com/{repository}/releases/download/v9.1/{}", file("v9.1"))
        );
        assert!(
            lists.is_newest(&name, &[0xaa; 32]) && !lists.is_newest(&name, &[0xbb; 32]) && !lists.is_newest(&name, &[])
        );
    }
}

#[test]
fn a_file_is_refused_with_a_reason_and_is_nobodys_then() {
    let model = models().unwrap().into_iter().find(|m| m.works).unwrap();
    let check = Check::new(&model.brand, &model.name).unwrap();
    let file = check.file(b"a text");
    assert_eq!(file.refusal.as_deref(), Some("the file is no firmware image"));
    assert_eq!((file.sha256.clone(), file.name.clone()), (None, None));
    let lists = lists();
    assert_eq!(lists.whose(&file), None);
    assert!(lists.names().iter().all(|name| lists.compare(name, &file).is_none()));
    assert!(check.too_long(1e12).unwrap().refusal.unwrap().contains("longer than everything"));
    assert!(check.too_long(1000.0).is_none());
}
