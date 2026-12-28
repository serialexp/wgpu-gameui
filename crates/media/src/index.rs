//! A look over an MP4's index before `re_mp4` reads it. That makes room for
//! what the index says it holds: a box as long as it claims to be, and a
//! list of every sample, though a few damaged bytes can claim four billion
//! samples of one size with nothing in the file to show for them. An
//! allocation that fails ends the process, which can't be caught, so what no
//! real file holds is refused here first.

use crate::MediaError;
use std::io::{Read, Seek, SeekFrom};

/// The most the index's boxes may take together. Ten hours of video with
/// sound have some 30 MB of them.
const MAX_BYTES: u64 = 128 << 20;
/// The most samples, over all tracks: some twenty hours of 60 pictures a
/// second with sound.
const MAX_SAMPLES: u64 = 8_000_000;

/// A box's place in the file.
struct Header {
    name: [u8; 4],
    /// Where what it holds starts.
    content: u64,
    end: u64,
}

/// What the index has claimed so far.
#[derive(Default)]
struct Claims {
    bytes: u64,
    samples: u64,
}

/// Check the index of the file of `length` bytes in `reader`: every box in
/// it lies within the one around it, and together they claim no more than a
/// real file's do. Leaves the reader anywhere.
pub(crate) fn check(reader: &mut (impl Read + Seek), length: u64) -> Result<(), MediaError> {
    let mut claims = Claims::default();
    let mut at = 0;
    while let Some(header) = read_header(reader, at, length)? {
        // Only the index is read whole. The samples' box running past the
        // end is left for the sample that does.
        if matches!(&header.name, b"moov" | b"moof" | b"ftyp" | b"emsg") {
            if header.end > length {
                return Err(damaged(&header.name, "runs past the end of the file"));
            }
            claims.bytes += header.end - at;
            if claims.bytes > MAX_BYTES {
                return Err(MediaError::Unsupported(format!(
                    "an index of more than {} MB",
                    MAX_BYTES >> 20
                )));
            }
            check_box(reader, &header, &mut claims)?;
        }
        at = header.end;
    }
    Ok(())
}

/// Check what is in a box of the index. The boxes it goes into are at most
/// five deep.
fn check_box(
    reader: &mut (impl Read + Seek),
    header: &Header,
    claims: &mut Claims,
) -> Result<(), MediaError> {
    // Where the box counts samples: one after the version and flags, in
    // `stsz` with a size for them all between.
    let count_at = match &header.name {
        b"stsz" => Some(8),
        b"trun" => Some(4),
        _ => None,
    };
    if let Some(count_at) = count_at {
        if header.end - header.content < count_at + 4 {
            return Err(damaged(&header.name, "is cut short"));
        }
        reader.seek(SeekFrom::Start(header.content + count_at))?;
        let mut count = [0; 4];
        reader.read_exact(&mut count)?;
        claims.samples += u64::from(u32::from_be_bytes(count));
        if claims.samples > MAX_SAMPLES {
            return Err(MediaError::Unsupported(format!(
                "an index of more than {MAX_SAMPLES} samples"
            )));
        }
    }
    let mut at = header.content;
    while at < header.end && holds_boxes(&header.name) {
        let Some(inner) = read_header(reader, at, header.end)? else {
            return Err(damaged(&header.name, "ends in part of a box"));
        };
        if inner.end > header.end {
            return Err(damaged(&inner.name, "runs past the box it is in"));
        }
        if belongs_in(&inner.name, &header.name) {
            check_box(reader, &inner, claims)?;
        }
        at = inner.end;
    }
    Ok(())
}

/// The boxes on the way to a track's sample tables, each only within the
/// one it belongs in, so that a damaged file can't nest them without end.
const PATHS: [(&[u8; 4], &[u8; 4]); 7] = [
    (b"moov", b"trak"),
    (b"trak", b"mdia"),
    (b"mdia", b"minf"),
    (b"minf", b"stbl"),
    (b"stbl", b"stsz"),
    (b"moof", b"traf"),
    (b"traf", b"trun"),
];

fn holds_boxes(name: &[u8; 4]) -> bool {
    PATHS.iter().any(|(outer, _)| *outer == name)
}

fn belongs_in(name: &[u8; 4], outer: &[u8; 4]) -> bool {
    PATHS.contains(&(outer, name))
}

/// The header of the box at `at`, in a file or box ending at `end`. `None`
/// where there is no room for one, or a length of zero says it is the last:
/// `re_mp4` stops there too.
fn read_header(
    reader: &mut (impl Read + Seek),
    at: u64,
    end: u64,
) -> Result<Option<Header>, MediaError> {
    if at.checked_add(8).is_none_or(|start| start > end) {
        return Ok(None);
    }
    reader.seek(SeekFrom::Start(at))?;
    let mut length = [0; 4];
    let mut name = [0; 4];
    reader.read_exact(&mut length)?;
    reader.read_exact(&mut name)?;
    let (length, header) = match u32::from_be_bytes(length) {
        0 => return Ok(None),
        // Too long for 32 bits: its length follows in 64.
        1 => {
            if at + 16 > end {
                return Err(damaged(&name, "is cut short"));
            }
            let mut length = [0; 8];
            reader.read_exact(&mut length)?;
            (u64::from_be_bytes(length), 16)
        }
        length => (u64::from(length), 8),
    };
    if length < header {
        return Err(damaged(&name, "is shorter than its own header"));
    }
    let Some(box_end) = at.checked_add(length) else {
        return Err(damaged(&name, "runs past the end of the file"));
    };
    Ok(Some(Header {
        name,
        content: at + header,
        end: box_end,
    }))
}

fn damaged(name: &[u8; 4], what: &str) -> MediaError {
    MediaError::Damaged(format!("its “{}” box {what}", name.escape_ascii()))
}

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
