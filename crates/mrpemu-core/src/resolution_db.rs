//! Resolution database: intended screen sizes for known package builds.
//!
//! A `.mrp` package carries no resolution metadata — the header and info
//! block are byte-identical across corpora organised by screen size — so the
//! platform size is an external property. This table maps an exact build
//! (content CRC32 plus byte size) to the screen size it was made for.
//!
//! Identity notes: `app_id` (header offset 72) is not usable as a key — the
//! corpus has only a few dozen distinct ids across thousands of packages and
//! one id spans several resolutions; `internal_name` collides as well when a
//! game ships several resolution builds. The content checksum identifies one
//! exact build, which is precisely what the mapping needs. Entries whose
//! bytes appear under conflicting labels are excluded from the shipped table.
//!
//! The table is generated from a curated local corpus by
//! `scripts/generate-resolution-db.py` and embedded here as data; unknown
//! builds fall back to [`DEFAULT_RESOLUTION`].

use std::collections::HashMap;
use std::sync::OnceLock;

/// Size used when the table has no entry and the user did not override.
pub const DEFAULT_RESOLUTION: (u16, u16) = (240, 320);

const EMBEDDED: &str = include_str!("../assets/resolution_db.txt");

struct Entry {
    size: u32,
    resolution: (u16, u16),
}

static ENTRIES: OnceLock<HashMap<u32, Entry>> = OnceLock::new();

/// Resolves the intended screen size for a package, or `None` when the
/// build is not listed.
pub fn lookup(crc32: u32, size: u32) -> Option<(u16, u16)> {
    let entry = ENTRIES.get_or_init(|| parse(EMBEDDED)).get(&crc32)?;
    // The size guard turns a theoretical CRC collision into a miss.
    (entry.size == size).then_some(entry.resolution)
}

/// Convenience wrapper over the machine's package bytes.
pub fn resolution_for_package(package: &[u8]) -> Option<(u16, u16)> {
    lookup(
        crc32fast::hash(package),
        u32::try_from(package.len()).unwrap_or(u32::MAX),
    )
}

/// Parses the text table: one entry per line,
/// `crc32 size width height name`, `#` starts a comment.
fn parse(contents: &str) -> HashMap<u32, Entry> {
    let mut entries = HashMap::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let (Some(crc), Some(size), Some(width), Some(height)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            log::warn!("resolution database: malformed line {line:?}");
            continue;
        };
        let (Ok(crc), Ok(size), Ok(width), Ok(height)) = (
            u32::from_str_radix(crc, 16),
            size.parse::<u32>(),
            width.parse::<u16>(),
            height.parse::<u16>(),
        ) else {
            log::warn!("resolution database: unparsable line {line:?}");
            continue;
        };
        if width == 0 || height == 0 {
            log::warn!("resolution database: zero-sized entry {line:?}");
            continue;
        }
        entries.insert(
            crc,
            Entry {
                size,
                resolution: (width, height),
            },
        );
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_matches_by_crc_and_size() {
        let entries = parse(
            "# comment\n\
             89abcdef  123456  320 480  game.mrp\n\
             deadbeef  999     240 400  other.mrp\n",
        );
        assert_eq!(entries.len(), 2);
        let entry = &entries[&0x89ab_cdef];
        assert_eq!(entry.size, 123_456);
        assert_eq!(entry.resolution, (320, 480));
    }

    #[test]
    fn rejects_malformed_lines_without_dropping_valid_entries() {
        let entries = parse(
            "not-a-crc 1 2 3 x\n\
             zzzzzzzz 1 2 3 x\n\
             00112233 10 240 400 ok.mrp\n\
             ffffffff 10 0 0 zero.mrp\n",
        );
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[&0x0011_2233].resolution, (240, 400));
    }

    #[test]
    fn embedded_table_parses_and_has_entries() {
        let entries = parse(EMBEDDED);
        assert!(
            entries.len() > 100,
            "the shipped resolution table should cover many builds, got {}",
            entries.len()
        );
        // Every entry must be a plausible feature-phone resolution.
        for entry in entries.values() {
            assert!(entry.resolution.0 >= 64 && entry.resolution.1 >= 64);
            assert!(entry.resolution.0 <= 1024 && entry.resolution.1 <= 1024);
            assert_ne!(entry.resolution, DEFAULT_RESOLUTION);
        }
    }

    #[test]
    fn unknown_package_resolves_to_none() {
        assert_eq!(resolution_for_package(b"not a package"), None);
    }
}
