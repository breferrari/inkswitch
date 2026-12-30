//! What the page can look at, and what it says of a firmware that was made for another model.
#![allow(clippy::unwrap_used)]

use inkswitch_web::{models, Check, Lists};

#[test]
fn only_a_model_that_works_can_be_looked_at() {
    for model in models().unwrap() {
        assert_eq!(Check::new(&model.brand, &model.name).is_ok(), model.works, "{} {}", model.brand, model.name);
    }
    assert!(Check::new("", "").is_err());
}

#[test]
fn a_firmware_of_another_model_is_told_by_its_sum_alone() {
    let model = models().unwrap().into_iter().find(|m| m.works).unwrap();
    let mut lists = Lists::new(&model.brand, &model.name).unwrap();
    let repository = lists.wanted().remove(0);
    // The pattern for this model, from the data: no firmware is named here.
    let data = include_str!("../../../profiles/releases.toml");
    let line = data.lines().skip_while(|l| !l.contains(&repository)).find(|l| l.starts_with("files")).unwrap();
    let ours = line.split('"').nth(3).unwrap().replace('*', "9");
    let digest = |byte: &str| format!("sha256:{}", byte.repeat(32));
    lists.add(&repository, "9", &ours, 1000.0, &digest("bb"));
    lists.came(&repository);
    assert_eq!(lists.for_another(&[0xbb; 32]), None, "what comes before its list is left out");
    lists.add(&repository, "9", &ours, 1000.0, &digest("aa"));
    lists.add(&repository, "9", "other-9.bin", 2000.0, &digest("bb"));
    assert_eq!(lists.for_another(&[0xbb; 32]).as_deref(), Some("other-9.bin"));
    assert_eq!((lists.for_another(&[0xaa; 32]), lists.for_another(&[0xcc; 32])), (None, None));
    assert_eq!(lists.for_another(&[0xbb; 31]), None);

    // What has no whole sum, no size or no known list is left out.
    for (list, size, digest) in [
        (repository.as_str(), 3000.0, "sha256:abc".to_owned()),
        (repository.as_str(), 3000.0, "cc".repeat(32)),
        (repository.as_str(), 3000.5, digest("cc")),
        (repository.as_str(), -1.0, digest("cc")),
        ("some/other", 3000.0, digest("cc")),
    ] {
        lists.add(list, "9", "other-9.bin", size, &digest);
    }
    assert_eq!(lists.for_another(&[0xcc; 32]), None);
}
