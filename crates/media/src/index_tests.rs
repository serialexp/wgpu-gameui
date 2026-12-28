use super::*;
use crate::test_fixtures::bytes;
use std::io::Cursor;

/// A box called `name` holding `content`.
fn mp4_box(name: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let length = content.len() as u32 + 8;
    [&length.to_be_bytes(), &name[..], content].concat()
}

/// `inner` in the boxes `names`, the outermost first.
fn within(names: &[&[u8; 4]], inner: Vec<u8>) -> Vec<u8> {
    names
        .iter()
        .rev()
        .fold(inner, |inner, name| mp4_box(name, &inner))
}

const TO_STBL: [&[u8; 4]; 5] = [b"moov", b"trak", b"mdia", b"minf", b"stbl"];

/// A sample size table of `count` samples, all `size` bytes long.
fn stsz(size: u32, count: u32) -> Vec<u8> {
    let content = [[0; 4], size.to_be_bytes(), count.to_be_bytes()].concat();
    mp4_box(b"stsz", &content)
}

/// A fragment's run of `count` samples, saying nothing of each.
fn trun(count: u32) -> Vec<u8> {
    mp4_box(b"trun", &[[0; 4], count.to_be_bytes()].concat())
}

fn check_bytes(file: &[u8]) -> Result<(), MediaError> {
    check(&mut Cursor::new(file), file.len() as u64)
}

#[track_caller]
fn assert_damaged(file: &[u8], says: &str) {
    match check_bytes(file) {
        Err(MediaError::Damaged(what)) => assert!(what.contains(says), "{what}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn real_files_pass() {
    for name in [
        "h264_aac.mp4",
        "baseline_full_range.mp4",
        "hevc.mp4",
        "mp3_audio.mp4",
        "late_video.mp4",
        "short_sound.mp4",
    ] {
        check_bytes(&bytes(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

#[test]
fn more_samples_than_any_file_has_are_refused() {
    let most = MAX_SAMPLES as u32;
    assert!(check_bytes(&within(&TO_STBL, stsz(1, most))).is_ok());
    for file in [
        within(&TO_STBL, stsz(1, u32::MAX)),
        within(&[b"moof", b"traf"], trun(u32::MAX)),
        // Counted over all the tables.
        [
            within(&TO_STBL, stsz(1, most)),
            within(&[b"moof", b"traf"], trun(1)),
        ]
        .concat(),
    ] {
        assert!(matches!(
            check_bytes(&file),
            Err(MediaError::Unsupported(_))
        ));
    }
}

#[test]
fn a_box_longer_than_what_it_is_in_is_damaged() {
    let mut table = stsz(1, 10);
    table[..4].copy_from_slice(&1_000u32.to_be_bytes());
    assert_damaged(&within(&TO_STBL, table), "“stsz” box runs past the box");

    let mut file = mp4_box(b"moov", &[]);
    file[..4].copy_from_slice(&1_000u32.to_be_bytes());
    assert_damaged(&file, "“moov” box runs past the end");
}

#[test]
fn a_box_too_short_for_what_it_says_is_damaged() {
    assert_damaged(
        &within(&TO_STBL, mp4_box(b"stsz", &[0; 11])),
        "“stsz” box is cut short",
    );
    assert_damaged(&mp4_box(b"moov", &[0; 5]), "ends in part of a box");
    let mut file = mp4_box(b"moov", &[]);
    file[3] = 7;
    assert_damaged(&file, "shorter than its own header");
}

/// A box of zero length inside another would never be got past.
#[test]
fn a_box_of_no_length_inside_another_is_damaged() {
    assert_damaged(&mp4_box(b"moov", &[0; 8]), "ends in part of a box");
}

#[test]
fn a_length_of_64_bits_is_read() {
    let table = stsz(1, u32::MAX);
    let moov = within(&TO_STBL, table);
    let content = &moov[8..];
    let mut long = [&1u32.to_be_bytes(), &b"moov"[..]].concat();
    long.extend((content.len() as u64 + 16).to_be_bytes());
    long.extend(content);
    assert!(matches!(
        check_bytes(&long),
        Err(MediaError::Unsupported(_))
    ));
    long[8..16].copy_from_slice(&u64::MAX.to_be_bytes());
    assert_damaged(&long, "“moov” box runs past the end");
}

/// Refused from its header alone: the reader holds no more than that.
#[test]
fn an_index_larger_than_any_file_has_is_refused_unread() {
    let length = MAX_BYTES as u32 + 1;
    let header = [&length.to_be_bytes(), &b"moov"[..]].concat();
    let checked = check(&mut Cursor::new(header), 1 << 32);
    assert!(matches!(checked, Err(MediaError::Unsupported(_))));
}

/// Boxes nested in themselves are not gone into.
#[test]
fn boxes_nested_without_end_are_no_trouble() {
    let mut file = Vec::new();
    for _ in 0..5_000 {
        file = mp4_box(b"trak", &file);
    }
    assert!(check_bytes(&mp4_box(b"moov", &file)).is_ok());
}
