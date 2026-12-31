//! The readers and firmwares of `profiles/`, and what the rules refuse in them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::models::{models, Model, Support};
use inkswitch_core::releases::{releases, Channel, Firmware, Known, Offered, Place, Source};
use inkswitch_core::shape::{Edge, Place as On};
use inkswitch_core::Profile;
use support::{repository, sources};

fn file(name: &str) -> String {
    fs::read_to_string(repository().join("profiles").join(name)).unwrap()
}

fn folders() -> Vec<String> {
    let entries = fs::read_dir(repository().join("profiles")).unwrap().map(Result::unwrap);
    entries.filter(|e| e.path().is_dir()).map(|e| e.file_name().into_string().unwrap()).collect()
}

fn read_models(text: &str) -> Result<Vec<Model>, String> {
    let folders = folders();
    models(text, &folders.iter().map(String::as_str).collect::<Vec<_>>()).map_err(|e| e.to_string())
}

fn names() -> Vec<String> {
    read_models(&file("models.toml")).unwrap().iter().map(Model::full_name).collect()
}

fn read_releases(text: &str) -> Result<Vec<Firmware>, String> {
    releases(text, &names()).map_err(|e| e.to_string())
}

/// `text` with one change is refused, and the refusal says why.
fn refused<T: std::fmt::Debug>(read: impl Fn(&str) -> Result<T, String>, text: &str, from: &str, to: &str, why: &str) {
    assert!(text.contains(from), "{from:?} is not in the case");
    read(text).expect("the case itself is right");
    let error = read(&text.replacen(from, to, 1)).expect_err(why);
    assert!(error.contains(why), "{from:?} to {to:?} gave {error:?}, and not {why:?}");
}

#[test]
fn what_works_comes_first_and_then_a_to_z() {
    let all = read_models(&file("models.toml")).unwrap();
    let mut brands: Vec<&str> = all.iter().map(|m| m.brand.as_str()).collect();
    brands.dedup();
    let works = |brand: &str| all.iter().any(|m| m.brand == brand && m.works());
    let mut wanted = brands.clone();
    wanted.sort_by_key(|b| (!works(b), b.to_lowercase()));
    wanted.dedup();
    assert_eq!(brands, wanted);
    for brand in brands {
        let of_it: Vec<&Model> = all.iter().filter(|m| m.brand == brand).collect();
        let mut wanted = of_it.clone();
        wanted.sort_by_key(|m| (!m.works(), m.name.to_lowercase()));
        assert_eq!(of_it, wanted);
    }
}

#[test]
fn the_order_of_the_file_does_not_matter() {
    let text = "[[model]]\nbrand = \"b\"\nname = \"2\"\nwhy_not = \"x\"\n[[model]]\nbrand = \"A\"\nname = \"1\"\nwhy_not = \"x\"\n\
                [[model]]\nbrand = \"c\"\nname = \"4\"\nprofile = \"p\"\n[[model]]\nbrand = \"c\"\nname = \"3\"\nwhy_not = \"x\"\n";
    let found = models(text, &["p"]).unwrap();
    assert_eq!(found.iter().map(Model::full_name).collect::<Vec<_>>(), ["c 4", "c 3", "A 1", "b 2"]);
}

#[test]
fn one_that_must_not_be_written_is_not_shown_and_gets_no_profile() {
    let text = file("models.toml");
    assert!(text.contains("never = "));
    assert!(read_models(&text).unwrap().iter().all(|m| !matches!(m.support, Support::Never(_))));
    let folder = format!("profile = {:?}\nnever = ", folders()[0]);
    refused(read_models, &text, "never = ", &folder, "gets no profile");
}

#[test]
fn each_profile_is_named_by_one_model_and_has_its_name() {
    let all = read_models(&file("models.toml")).unwrap();
    for folder in folders() {
        let text = |name: &str| fs::read_to_string(repository().join("profiles").join(&folder).join(name)).unwrap();
        let profile = Profile::parse(&text("reader.toml"), &text("partitions.csv")).unwrap();
        let of_it = |m: &&Model| m.support.folder() == Some(folder.as_str());
        let named: Vec<String> = all.iter().filter(of_it).map(Model::full_name).collect();
        assert_eq!(named, [profile.model]);
    }
}

#[test]
fn a_model_that_does_not_fit_is_refused() {
    let text = "[[model]]\nbrand = \"B\"\nname = \"one\"\nprofile = \"P\"\n\
                [[model.mixed_up_with]]\nmodel = \"two\"\nquestion = \"Which?\"\n\
                [model.logo]\nfile = \"b.svg\"\nfrom = \"https://b.example\"\nallowed_by = \"its rules\"\n\
                [[model]]\nbrand = \"B\"\nname = \"two\"\nwhy_not = \"Later.\"\n";
    let folder = folders()[0].clone();
    let text = text.replace("\"P\"", &format!("{folder:?}"));
    for (from, to, why) in [
        ("brand = \"B\"", "brand = \"\"", "brand"),
        ("brand = \"B\"\n", "", "brand"),
        ("name = \"one\"", "name = \" one\"", "name"),
        ("name = \"one\"", "name = \"o\\nne\"", "name"),
        ("name = \"two\"", "name = \"one\"", "twice"),
        (folder.as_str(), "nowhere", "nowhere"),
        ("why_not = \"Later.\"", "", "needs one of"),
        ("why_not = \"Later.\"", "why_not = \"\"", "why_not"),
        ("why_not = \"Later.\"", "why_not = \"Later.\"\nprofile = \"x\"", "names the profile x"),
        ("why_not = \"Later.\"", "why_not = \"Later.\"\nnever = \"No.\"", "needs one of"),
        ("why_not = \"Later.\"", "why_not = \"Later.\"\nmixed_up_with = []", "mixed up"),
        ("model = \"two\"", "model = \"three\"", "three"),
        ("model = \"two\"", "model = \"one\"", "mixed up with one"),
        ("question = \"Which?\"\n", "", "question"),
        ("allowed_by = \"its rules\"", "", "allowed_by"),
    ] {
        refused(read_models, &text, from, to, why);
    }
}

/// It has all that a build needs, and nobody is offered it.
#[test]
fn a_model_with_a_profile_and_a_reason_against_it_does_not_work_yet() {
    let folder = folders()[0].clone();
    let text = format!("[[model]]\nbrand = \"B\"\nname = \"one\"\nprofile = {folder:?}\nwhy_not = \"Later.\"\n");
    let model = read_models(&text).unwrap().remove(0);
    assert!(!model.works());
    assert_eq!(model.support.folder(), Some(folder.as_str()));
    assert!(read_models(&text.replace("why_not = \"Later.\"\n", "")).unwrap()[0].works());
}

#[test]
fn a_shape_lies_on_its_body() {
    let all = read_models(&file("models.toml")).unwrap();
    // The keys that the boot menu knows, and the one that restarts the reader, are drawn on what works.
    for model in all.iter().filter(|m| m.works()) {
        let keys: Vec<&str> = model.shape.as_ref().unwrap().keys.iter().map(|key| key.role.as_str()).collect();
        for role in ["Left", "Right", "Power", "Reset"] {
            assert_eq!(keys.iter().filter(|key| **key == role).count(), 1, "{} {role}", model.full_name());
        }
    }
    let text = "[[model]]\nbrand = \"B\"\nname = \"one\"\nwhy_not = \"Later.\"\n[model.shape]\nbody = [60, 100.25]\ncorner = 3\n\
                screen = [5, 5, 50, 80]\nkeys = [\n{ role = \"Side\", edge = \"top\", at = 50, long = 10 },\n\
                { role = \"Seen\", front = [5, 90, 10, 2] },\n{ role = \"Felt\", touch = [30, 92, 8] },\n]\n";
    let shape = read_models(text).unwrap().remove(0).shape.unwrap();
    assert_eq!((shape.body, shape.corner, shape.screen), ([6000, 10025], Some(300), [500, 500, 5000, 8000]));
    assert_eq!(shape.keys[0].place, On::Edge(Edge::Top, [5000, 1000]));
    assert_eq!(shape.keys[1].place, On::Front([500, 9000, 1000, 200]));
    assert_eq!(shape.keys[2].place, On::Touch([3000, 9200, 800]));
    assert_eq!(read_models(&text[..text.find("[model.shape]").unwrap()]).unwrap()[0].shape, None);
    for (from, to, why) in [
        ("[60, 100.25]", "[60]", "body"),
        ("[60, 100.25]", "[60, -1]", "body"),
        ("[60, 100.25]", "[54, 100]", "does not fit"),
        ("corner = 3", "corner = 31", "does not fit"),
        ("screen = [5, 5, 50, 80]", "", "screen"),
        ("[5, 5, 50, 80]", "[5, 5, 0, 80]", "does not fit"),
        ("\"top\"", "\"back\"", "edge"),
        ("at = 50, long = 10", "at = 51, long = 10", "Side is not on the body"),
        ("at = 50, long = 10", "at = 50", "long"),
        ("front = [5, 90, 10, 2]", "front = [55, 90, 10, 2]", "Seen is not on the body"),
        ("touch = [30, 92, 8]", "touch = [2, 92, 8]", "Felt is not on the body"),
        ("touch = [30, 92, 8]", "touch = [30, 92, 8], edge = \"top\"", "needs one of"),
        ("touch = [30, 92, 8]", "front = [5, 90, 10, 2]", "one place"),
        ("role = \"Felt\", ", "", "role"),
        ("keys = [", "buttons = [", "keys"),
    ] {
        refused(read_models, text, from, to, why);
    }
}

#[test]
fn only_a_build_of_the_night_may_have_the_name_of_its_release() {
    let all = read_releases(&file("releases.toml")).unwrap();
    for one in &all {
        assert!(one.may_call_itself(&one.name) && !one.may_call_itself("") && !one.may_call_itself("Nobody's"));
        for other in all.iter().filter(|other| other.name != one.name) {
            let is_its_release = one.channel == Channel::Nightly && one.name.starts_with(&format!("{} ", other.name));
            assert_eq!(one.may_call_itself(&other.name), is_its_release, "{} {}", one.name, other.name);
        }
    }
    assert!(all.iter().any(|one| all.iter().any(|other| one.name != other.name && one.may_call_itself(&other.name))));
}

#[test]
fn the_known_firmwares_say_where_they_were_seen() {
    let all = read_releases(&file("releases.toml")).unwrap();
    let models = read_models(&file("models.toml")).unwrap();
    assert!(all
        .iter()
        .all(|f| f.files.iter().any(|(m, _)| models.iter().any(|one| one.works() && one.full_name() == *m))));
    let places: Vec<Place> = all.iter().flat_map(|f| f.seen.iter().map(|s| s.on)).collect();
    assert!(places.contains(&Place::Reader) && places.contains(&Place::Emulator));
    for firmware in &all {
        for seen in &firmware.seen {
            let of = |sum| firmware.known(&seen.model, &seen.version, sum);
            // The best place counts, if the same file was seen in both.
            let same = firmware.seen.iter().filter(|s| (&s.model, s.sha256) == (&seen.model, seen.sha256));
            let best = Known::ThisFile(same.map(|s| s.on).max().unwrap());
            assert_eq!(of(&seen.sha256), best);
            assert!(seen.app_sha256.iter().all(|sum| of(sum) == best));
            // The proof has the version and the day.
            let proof = fs::read_to_string(repository().join(&seen.proof)).unwrap();
            assert!(proof.contains(&seen.version) && proof.contains(&seen.date), "{} {}", firmware.name, seen.proof);
        }
    }
}

#[test]
fn a_version_is_not_a_file_and_a_reader_counts_more_than_the_emulator() {
    let one = |on: &str, sum: &str| {
        format!(
            "[[firmware.seen]]\nmodel = {:?}\nversion = \"1\"\nsha256 = \"{}\"\nproof = \"p.md\"\non = \"{on}\"\ndate = \"2026-01-01\"\n",
            names()[0],
            sum.repeat(32)
        )
    };
    let head = "[[firmware]]\nname = \"F\"\nproject = \"https://f.example\"\nchannel = \"release\"\nfiles = {}\nupdate = \"not known\"\n";
    let read = |text: String| read_releases(&text).unwrap().remove(0);
    let (reader, emulator) = (one("reader", "aa"), one("emulator", "bb"));
    let both = read(format!("{head}{reader}{emulator}"));
    let known = |version: &str, sum: u8| both.known(&names()[0], version, &[sum; 32]);
    assert_eq!(known("1", 0xaa), Known::ThisFile(Place::Reader));
    assert_eq!(known("1", 0xbb), Known::ThisFile(Place::Emulator));
    assert_eq!(known("1", 0xcc), Known::ThisVersion(Place::Reader));
    assert_eq!(known("2", 0xcc), Known::No);
    assert_eq!(both.known(&names()[1], "1", &[0xaa; 32]), Known::No);
    assert_eq!(both.seen[0].slept_and_woke, None);
    assert_eq!(read(head.to_owned()).known(&names()[0], "1", &[0xaa; 32]), Known::No);
}

/// The names are as two projects have them, in two of their releases.
#[test]
fn a_file_is_another_models_only_if_its_release_has_one_for_this_model_too() {
    let model = &names()[0];
    let head = "[[firmware]]\nname = \"F\"\nproject = \"https://f.example\"\nchannel = \"release\"\nupdate = \"not known\"\nlist = \"a/b\"\n";
    let firmware = read_releases(&format!("{head}files = {{ {model:?} = \"f-*-ours.bin\" }}\n")).unwrap().remove(0);
    let list: Vec<Offered> = [
        ("2", "f-2-ours.bin", 1),
        ("2", "f-2-other.bin", 2),
        ("2", "firmware-ours.bin", 1), // the same file under an older name
        ("1rc", "ours-1rc.bin", 3),    // named in another way, so nobody knows
        ("1rc", "other-1rc.bin", 4),
        ("0", "firmware.bin", 5),
    ]
    .map(|(release, name, sum)| Offered { release: release.into(), name: name.into(), size: 9, sha256: [sum; 32] })
    .into();
    let another = |sum| firmware.for_another(model, &list, &[sum; 32]).map(|file| file.name.as_str());
    assert_eq!([1, 2, 3, 4, 5, 6].map(another), [None, Some("f-2-other.bin"), None, None, None, None]);
    assert_eq!(firmware.for_another(&names()[1], &list, &[2; 32]), None);
    // A pattern fits from the first letter to the last.
    for name in ["xf-2-ours.bin", "f-2-ours.bin.txt", "f-ours.bin"] {
        let list = [("2", name, 1), ("2", "f-2-other.bin", 2)].map(|(release, name, sum)| Offered {
            release: release.into(),
            name: name.into(),
            size: 9,
            sha256: [sum; 32],
        });
        assert_eq!(firmware.for_another(model, &list, &[2; 32]), None, "{name}");
    }
}

#[test]
fn a_firmware_that_does_not_fit_is_refused() {
    let text = format!(
        "[[firmware]]\nname = \"F\"\nproject = \"https://f.example/f\"\nlist = \"a/b\"\nchannel = \"release\"\n\
         files = {{ {model:?} = \"f-*.bin\" }}\npackage = true\nupdate = \"not known\"\n\
         [[firmware.seen]]\nmodel = {model:?}\nversion = \"1\"\nsha256 = \"{sum}\"\napp_sha256 = \"{sum}\"\nproof = \"p.md\"\non = \"reader\"\ndate = \"2026-01-31\"\nslept_and_woke = true\n\
         [[firmware.not_seen_to_work]]\nmodel = {model:?}\nversion = \"0\"\nway = \"Take 1.\"\n",
        model = names()[0],
        sum = "ab".repeat(32),
    );
    let first = read_releases(&text).unwrap().remove(0);
    assert_eq!((first.files[0].1.clone(), first.update), (Source::Pattern("f-*.bin".to_owned()), None));
    let second = format!("{text}{text}").replacen("name = \"F\"", "name = \"G\"", 1);
    let model = format!("{:?}", names()[0]);
    for (from, to, why) in [
        ("name = \"F\"", "name = \"123456789012345678901234567890123\"", "menu cannot show"),
        ("name = \"F\"", "name = \"Fé\"", "menu cannot show"),
        ("https://f.example/f", "http://f.example/f", "https"),
        ("https://f.example/f", "https://f", "https"),
        ("list = \"a/b\"", "list = \"a\"", "repository"),
        ("list = \"a/b\"\n", "", "needs a list"),
        ("\"release\"", "\"weekly\"", "channel"),
        (&format!("{{ {model}"), "{ \"no reader\"", "no reader is no model"),
        ("f-*.bin", "http://f.example/x.bin", "https"),
        ("package = true", "package = \"yes\"", "package"),
        ("update = \"not known\"\n", "", "update"),
        ("abab", "ab", "sha256"),
        ("abab", "abzz", "sha256"),
        ("on = \"reader\"", "on = \"desk\"", "reader or emulator"),
        ("2026-01-31", "31.1.2026", "date"),
        ("slept_and_woke = true", "slept_and_woke = \"yes\"", "slept_and_woke"),
        ("proof = \"p.md\"\n", "", "proof"),
        ("app_sha256", "app_sum", "needs the app_sha256"),
        ("version = \"0\"", "version = \"1\"", "seen to work and not"),
        ("way = \"Take 1.\"", "", "way"),
    ] {
        refused(read_releases, &text, from, to, why);
    }
    refused(read_releases, &second, "name = \"G\"", "name = \"F\"", "twice");
}

#[test]
fn no_source_file_names_a_brand_or_a_firmware() {
    let mut names: Vec<String> = read_models(&file("models.toml")).unwrap().into_iter().map(|m| m.brand).collect();
    names.extend(read_releases(&file("releases.toml")).unwrap().into_iter().map(|f| f.name));
    for (path, text) in sources() {
        for name in &names {
            assert!(!text.contains(name.as_str()), "{} names {name}", path.display());
        }
    }
}

/// Without a mark of its own, a firmware for this model and another one could not be told from one for the other alone.
#[test]
fn each_model_with_a_profile_has_marks() {
    let marks = inkswitch_core::marks::marks(&file("models.toml")).unwrap();
    for model in read_models(&file("models.toml")).unwrap().iter().filter(|m| m.works()) {
        assert!(marks.iter().any(|mark| mark.model == model.full_name()), "{}", model.full_name());
    }
}
