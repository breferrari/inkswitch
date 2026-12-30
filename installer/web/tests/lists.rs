//! What the page can say of the firmwares that an owner can choose, before and after GitHub answered.
#![allow(clippy::unwrap_used, clippy::panic)]

use inkswitch_web::{models, releases, Check, Lists, Offer};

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
    }
    assert_eq!(lists.page("Nobody's"), None);
    let offers = lists.offers();
    assert_eq!(offers.iter().map(|o| o.firmware.clone()).collect::<Vec<_>>(), names, "each once");
    assert!(offers
        .iter()
        .all(|o| o.version.is_none() && o.address.is_none() && !o.is(&[]) && names.contains(&o.under)));
    let nightly = offers.iter().find(|o| o.which == "nightly").unwrap();
    assert!(nightly.under != nightly.firmware && nightly.firmware.starts_with(&nightly.under));
    assert!(offers.iter().all(|o| o.which == "nightly" || (o.which == "current" && o.under == o.firmware)));
}

#[test]
fn the_current_and_the_previous_version_have_a_size_and_an_address() {
    let mut lists = lists();
    let data = include_str!("../../../profiles/releases.toml");
    for repository in lists.wanted() {
        // The pattern for this model, from the data: no firmware is named here.
        let line = data.lines().skip_while(|l| !l.contains(&repository)).find(|l| l.starts_with("files")).unwrap();
        let file = |version: &str| line.split('"').nth(3).unwrap().replace('*', version);
        lists.came(&repository);
        lists.add(&repository, "v9.1", &file("v9.1"), 5_000_000.0, &format!("sha256:{}", "aa".repeat(32)));
        lists.add(&repository, "v9.2rc", &file("v9.2rc"), 1.0, &format!("sha256:{}", "bb".repeat(32)));
        lists.add(&repository, "8.10", &file("8.10"), 7.0, &format!("sha256:{}", "cc".repeat(32)));
        lists.add(&repository, "8.9", &file("8.9"), 8.0, &format!("sha256:{}", "dd".repeat(32)));
        let here = |o: &Offer| o.address.as_ref().is_some_and(|a| a.contains(&repository));
        let offers: Vec<_> = lists.offers().into_iter().filter(here).collect();
        let [current, previous] = &offers[..] else { panic!("{offers:?}") };
        assert_eq!(
            (current.which.as_str(), current.version.as_deref(), current.size),
            ("current", Some("9.1"), Some(5e6))
        );
        assert_eq!(
            (previous.which.as_str(), previous.version.as_deref(), previous.size),
            ("previous", Some("8.10"), Some(7.0))
        );
        assert_eq!((&previous.firmware, &previous.under), (&current.firmware, &current.firmware));
        let address = format!("https://github.com/{repository}/releases/download/v9.1/{}", file("v9.1"));
        assert_eq!(current.address.as_deref(), Some(address.as_str()));
        assert!(current.is(&[0xaa; 32]) && !current.is(&[0xbb; 32]) && !current.is(&[]) && previous.is(&[0xcc; 32]));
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
