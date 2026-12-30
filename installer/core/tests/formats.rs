//! The formats, against the same cases as the C code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::fs;

use inkswitch_core::image::{self, Content};
use inkswitch_core::record::{self, Sector};
use inkswitch_core::table::{self, Checksum, Fault};
use support::{cases, pieces, repository, unhex, value};

#[test]
fn every_image_case() {
    let cases = cases("images.txt");
    assert!(cases.len() >= 20);
    for (name, lines) in &cases {
        let slot: u32 = value(lines, "slot").unwrap().parse().unwrap();
        let data = pieces(lines);
        let read = |at: u32, n: u32| {
            assert!(at + n <= slot, "{name}: read outside the slot");
            let mut out = vec![0xFF; n as usize];
            for (from, bytes) in &data {
                for (i, byte) in bytes.iter().enumerate() {
                    if let Some(place) = (from + i).checked_sub(at as usize).and_then(|i| out.get_mut(i)) {
                        *place = *byte;
                    }
                }
            }
            Ok::<_, ()>(out)
        };
        let content = image::read(slot, read).unwrap();
        let state = match &content {
            Content::None => "none",
            Content::Broken => "broken",
            Content::Image(i) if i.details.is_none() => "no-details",
            Content::Image(_) => "ok",
        };
        assert_eq!(state, value(lines, "state").unwrap(), "{name}");
        if let Content::Image(image) = content {
            assert_eq!(image.chip.to_string(), value(lines, "chip").unwrap(), "{name}");
            assert_eq!(image.length.to_string(), value(lines, "length").unwrap(), "{name}");
            let hash = value(lines, "sha256").filter(|h| *h != "-").map(unhex);
            assert_eq!(image.sha256.map(|h| h.to_vec()), hash, "{name}");
            let details = image.details.as_ref();
            assert_eq!(details.map(|d| d.name.as_str()), value(lines, "name"), "{name}");
            assert_eq!(details.map(|d| d.version.as_str()), value(lines, "version"), "{name}");
        }
    }
}

#[test]
fn a_read_that_fails_is_passed_on() {
    assert_eq!(image::read(4096, |_, _| Err::<Vec<u8>, _>("gone")), Err("gone"));
}

#[test]
fn every_table_case() {
    let cases = cases("tables.txt");
    assert!(cases.len() >= 18);
    for (name, lines) in &cases {
        let bytes = unhex(&lines.iter().filter_map(|l| l.strip_prefix('@')).collect::<String>());
        let table = table::parse(&bytes, value(lines, "flash").unwrap().parse().unwrap());
        let state = match table.fault {
            None => "ok",
            Some(Fault::Empty) => "empty",
            Some(Fault::Damaged) => "damaged",
            Some(Fault::Outside) => "outside",
            Some(Fault::Overlap) => "overlap",
        };
        assert_eq!(state, value(lines, "state").unwrap(), "{name}");
        let got: Vec<String> = table
            .partitions
            .iter()
            .map(|p| {
                let flag = if p.flags & table::READONLY != 0 { " readonly" } else { "" };
                format!("{} {} {} {} {}{flag}", p.kind, p.subtype, p.offset, p.size, p.label)
            })
            .collect();
        let want: Vec<&str> = lines.iter().filter_map(|l| l.strip_prefix("partition ")).collect();
        assert_eq!(got, want, "{name}");
        match name.as_str() {
            "the-table-that-is-installed" => assert_eq!(table.checksum, Checksum::Right),
            "without-an-md5" => assert_eq!(table.checksum, Checksum::Missing),
            "only-an-md5" => assert_eq!(table.checksum, Checksum::Wrong),
            _ => {}
        }
    }
}

#[test]
fn the_record() {
    let bytes = fs::read(repository().join("common/testdata/record-v1.bin")).unwrap();
    let mut sector = bytes.clone();
    sector.resize(4096, 0xFF);
    let Sector::Valid(record) = record::decode(&sector) else { panic!("not read") };
    assert_eq!((record.sequence, record.chosen), (0x0102_0304, 1));
    assert_eq!((record.layout_changed, record.otadata_seen, record.displaced), (true, [7, 8], "d".repeat(32)));
    assert_eq!((record.slots[0].name.as_str(), record.slots[0].version.as_str()), ("first-firmware", "1.2.3"));
    assert_eq!(record.slots[0].sha256.to_vec(), (0..32).collect::<Vec<u8>>());
    assert_eq!((record.slots[1].name.clone(), record.slots[1].version.clone()), ("a".repeat(32), "v".repeat(32)));
    assert_eq!(record.slots[1].sha256.to_vec(), (0x80..0xA0).collect::<Vec<u8>>());

    for i in 0..bytes.len() {
        let mut changed = bytes.clone();
        changed[i] ^= 1;
        assert_eq!(record::decode(&changed), Sector::Unusable, "byte {i} changed");
        assert_eq!(record::decode(&bytes[..i]), Sector::Unusable, "cut to {i}");
    }
    let sealed = |mut b: Vec<u8>| {
        let end = b.len() - 4;
        let crc = inkswitch_core::crc32(&b[..end]).to_le_bytes();
        b[end..].copy_from_slice(&crc);
        record::decode(&b)
    };
    let with = |at: usize, v: u8| {
        let mut b = bytes.clone();
        b[at] = v;
        sealed(b)
    };
    assert_eq!(with(4, 2), Sector::Later);
    assert_eq!([with(4, 0), with(12, 2), with(13, 2), with(15, 2)], [const { Sector::Unusable }; 4]);
}

#[test]
fn the_record_with_the_hash_of_what_is_missing() {
    let first = fs::read(repository().join("common/testdata/record-v1.bin")).unwrap();
    let second = fs::read(repository().join("common/testdata/record-v1-with-hash.bin")).unwrap();
    // As an installer from before the hash reads it: the record is the same.
    assert_eq!(second[..first.len()], first);
    let read = |bytes: &[u8]| {
        let Sector::Valid(record) = record::decode(bytes) else { panic!("not read") };
        *record
    };
    let (without, with) = (read(&first), read(&second));
    assert_eq!(with.displaced_sha256.to_vec(), (0x40..0x60).collect::<Vec<u8>>());
    assert_eq!((record::encode(&without).unwrap(), record::encode(&with).unwrap()), (first.clone(), second.clone()));
    assert_eq!(record::Record { displaced_sha256: [0; 32], ..with }, without);
    // With a damage or a cut behind the record, only the hash is not known.
    for i in first.len()..second.len() {
        let mut changed = second.clone();
        changed[i] ^= 1;
        assert_eq!(read(&changed), without, "byte {i} changed");
        assert_eq!(read(&second[..i]), without, "cut to {i}");
    }
    // The hash behind an earlier record is not taken for this one's.
    let next = record::Record { sequence: without.sequence + 1, ..without };
    let mut stale = second;
    stale[..first.len()].copy_from_slice(&record::encode(&next).unwrap());
    assert_eq!(read(&stale), next);
}
