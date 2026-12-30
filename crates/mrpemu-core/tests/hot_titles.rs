//! Regression gates for titles that were reported broken. Each gate replays
//! a scripted input sequence on the real package and asserts the semantic
//! outcome of a fixed defect, so every test needs the local reference corpus
//! and is ignored by default:
//!
//! `cargo test --release -p mrpemu-core --test hot_titles -- --ignored --nocapture`
//!
//! Run it with `--release`: a debug build needs minutes to interpret the
//! replayed frames.

use mrpemu_core::display::Screen;
use mrpemu_core::emulator::{MrpMachine, FRAME_RATE};
use mrpemu_core::package::MrpPackage;
use mrpemu_core::MrpKey;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Six confirm presses that carry a title from its first prompt into
/// gameplay, the schedule the compatibility screenshots use.
const BRING_UP_PRESSES: [(u32, MrpKey); 6] = [
    (30, MrpKey::LeftSoft),
    (50, MrpKey::Ok),
    (85, MrpKey::LeftSoft),
    (105, MrpKey::Ok),
    (140, MrpKey::LeftSoft),
    (160, MrpKey::Ok),
];

fn corpus_root() -> PathBuf {
    // Worktrees keep the git-ignored corpus out; point MRPEMU_CORPUS_ROOT at
    // the main checkout when running there.
    std::env::var_os("MRPEMU_CORPUS_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../../tmp/mrp_game/热门游戏"))
}

/// Replays `presses` on `path` for `frames` frames (a press lasts four
/// frames) and hands every presented frame to `observe`.
fn replay(
    path: &Path,
    frames: u32,
    presses: &[(u32, MrpKey)],
    mut observe: impl FnMut(usize, &Screen),
) {
    let mut machine = MrpMachine::from_path(path)
        .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    for frame in 0..frames {
        for (press_frame, key) in presses {
            if frame == *press_frame {
                machine.input_mut().press(*key);
            }
            if frame == press_frame + 4 {
                machine.input_mut().release(*key);
            }
        }
        machine.run_frame_at(Duration::from_secs_f64(f64::from(frame) / FRAME_RATE));
        assert!(
            machine.boot_error().is_none(),
            "boot failed: {:?}",
            machine.boot_error()
        );
        observe(frame as usize, machine.screen());
    }
}

fn distinct_colors(screen: &Screen) -> usize {
    screen.pixels().iter().collect::<HashSet<&u16>>().len()
}

/// The share of 16x16 lattice cells that are a pixel-exact copy of one of
/// `tiles`, at the lattice phase where it is highest. Returns `(matched,
/// cells)` for that phase.
fn tile_lattice_match(screen: &Screen, tiles: &HashMap<u16, Vec<Vec<u16>>>) -> (usize, usize) {
    let (width, height) = (screen.width() as usize, screen.height() as usize);
    let pixels = screen.pixels();
    let mut best = (0usize, 0usize);
    for phase_y in 0..16 {
        for phase_x in 0..16 {
            let mut cells = 0usize;
            let mut matched = 0usize;
            let mut top = phase_y;
            while top + 16 <= height {
                let mut left = phase_x;
                while left + 16 <= width {
                    cells += 1;
                    let is_tile =
                        tiles
                            .get(&pixels[top * width + left])
                            .is_some_and(|candidates| {
                                candidates.iter().any(|tile| {
                                    (0..16).all(|row| {
                                        pixels[(top + row) * width + left
                                            ..(top + row) * width + left + 16]
                                            == tile[row * 16..row * 16 + 16]
                                    })
                                })
                            });
                    matched += usize::from(is_tile);
                    left += 16;
                }
                top += 16;
            }
            let better = matched * best.1 > best.0 * cells;
            if better || (matched * best.1 == best.0 * cells && cells > best.1) {
                best = (matched, cells);
            }
        }
    }
    best
}

/// 口袋灵兽 renders its tile map into a 256-px-wide off-screen buffer: it
/// points `mr_screenBuf` there and writes `mr_screen_w` through the exported
/// screen variables before drawing the tiles. The platform stride is that
/// width, so the visible map is a lattice of whole 16x16 tiles from the
/// package's own tile set. With the configured 240-px stride every row is
/// sheared by 16 pixels and no cell matches a tile.
#[test]
#[ignore = "requires the local reference corpus under tmp/mrp_game"]
fn tile_background_is_composed_of_whole_tiles() {
    let path = corpus_root().join("口袋灵兽.mrp");
    let package =
        MrpPackage::parse(std::fs::read(&path).expect("read package")).expect("parse package");
    // The tile set of the opening map: 16x16 tiles in a 112x48 RGB565 image.
    let (set_width, set_height) = (112usize, 48usize);
    let tile_set = package.read_entry("map5!112!48.bmp").expect("tile set");
    assert_eq!(
        tile_set.len(),
        set_width * set_height * 2,
        "headerless RGB565"
    );
    let pixel = |x: usize, y: usize| {
        u16::from_le_bytes([
            tile_set[(y * set_width + x) * 2],
            tile_set[(y * set_width + x) * 2 + 1],
        ])
    };
    // Structured tiles only (a single-color tile matches any flat area),
    // keyed by their top-left pixel.
    let mut tiles: HashMap<u16, Vec<Vec<u16>>> = HashMap::new();
    for top in (0..set_height).step_by(16) {
        for left in (0..set_width).step_by(16) {
            let tile: Vec<u16> = (0..16)
                .flat_map(|row| (0..16).map(move |col| pixel(left + col, top + row)))
                .collect();
            if tile.iter().any(|&value| value != tile[0]) {
                tiles.entry(tile[0]).or_default().push(tile);
            }
        }
    }
    assert!(!tiles.is_empty(), "the tile set holds structured tiles");

    let mut outcome = ((0usize, 0usize), 0usize);
    replay(&path, 200, &BRING_UP_PRESSES, |frame, screen| {
        if frame + 1 == 200 {
            outcome = (tile_lattice_match(screen, &tiles), distinct_colors(screen));
        }
    });
    let ((matched, cells), colors) = outcome;
    assert!(cells > 0, "the screen holds at least one lattice cell");
    assert!(
        matched * 3 >= cells,
        "only {matched} of {cells} lattice cells are whole tiles on a frame with {colors} colors: \
         the map was not drawn on the guest's surface stride"
    );
}

/// 斯芬克斯神兽传说3 confirms its first prompt with the left soft key and
/// then runs a synchronous SDK check: roughly 47 million guest instructions
/// of memory scanning inside the key handler before the logo and the sound
/// prompt appear. With the per-call instruction cap at the old 32 million the
/// handler was cut off and the screen stayed at the monochrome check notice.
#[test]
#[ignore = "requires the local reference corpus under tmp/mrp_game"]
fn synchronous_check_in_a_key_handler_reaches_the_title_screen() {
    let path = corpus_root().join("斯芬克斯神兽传说3(破解版).mrp");
    let presses = [(30, MrpKey::LeftSoft), (620, MrpKey::LeftSoft)];
    let (mut logo_seen, mut prompt_waited, mut title_seen) = (false, true, false);
    replay(&path, 660, &presses, |frame, screen| {
        let colors = distinct_colors(screen);
        match frame {
            // The check runs inside the frame-30 handler; the logo follows.
            31..60 => logo_seen |= colors >= 64,
            // The sound prompt is monochrome text until the next key.
            300..621 => prompt_waited &= colors <= 4,
            621.. => title_seen |= colors >= 64,
            _ => {}
        }
    });
    assert!(
        logo_seen,
        "the SDK check did not complete after the first key: no logo appeared"
    );
    assert!(
        prompt_waited,
        "the game did not wait at the monochrome sound prompt"
    );
    assert!(
        title_seen,
        "the title screen did not appear after confirming the sound prompt"
    );
}

/// 斯芬克斯神兽传说3 caches package members under the spelling stored in
/// the package and later asks for them as spelled in a script (`UID.scene`
/// for `uid.scene`). The phone's file system ignores letter case, so the
/// lookup has to as well: with an exact match alone the engine's loader
/// spins on a corrupted name until the per-call cap, and the loading tip
/// never leaves the screen.
#[test]
#[ignore = "requires the local reference corpus under tmp/mrp_game"]
fn new_game_passes_the_loading_tip_into_the_map() {
    let path = corpus_root().join("斯芬克斯神兽传说3(破解版).mrp");
    // The prompt and the sound prompt take the soft key; the title leads to
    // the weapon screen, where OK picks and the soft key confirms; the
    // prologue's first page is skipped with the right soft key.
    let presses = [
        (30, MrpKey::LeftSoft),
        (620, MrpKey::LeftSoft),
        (660, MrpKey::LeftSoft),
        (700, MrpKey::Ok),
        (740, MrpKey::LeftSoft),
        (800, MrpKey::RightSoft),
    ];
    let mut title = None;
    let (mut map_seen, mut map_steady) = (false, true);
    replay(&path, 900, &presses, |frame, screen| match frame {
        650 => title = Some(screen.pixels().to_vec()),
        840.. => {
            let is_map = distinct_colors(screen) >= 64 && Some(screen.pixels()) != title.as_deref();
            map_seen |= is_map;
            map_steady &= is_map;
        }
        _ => {}
    });
    assert!(
        map_seen,
        "the loading tip never gave way to the map after the prologue was skipped"
    );
    assert!(map_steady, "the game did not stay on its map");
}

/// The opening village precedes a mandatory plugin call. A stale download
/// used to shadow the mounted plugin and send the player back to the title.
#[test]
#[ignore = "requires the local reference corpus and MRPEMU_SYSTEM_DIR"]
fn village_story_reaches_the_first_quest_with_a_mounted_plugin() {
    let path = corpus_root().join("斯芬克斯神兽传说3(破解版).mrp");
    let mut machine = MrpMachine::from_path(&path).unwrap();
    let system = PathBuf::from(std::env::var_os("MRPEMU_SYSTEM_DIR").expect("MRPEMU_SYSTEM_DIR"));
    let plugin = "plugins/netpay.mrp";
    machine
        .vfs_mut()
        .write(plugin, std::fs::read(system.join(plugin)).unwrap());
    let cache = std::env::temp_dir().join(format!("mrpemu-plugin-test-{}", std::process::id()));
    std::fs::create_dir(&cache).unwrap();
    std::fs::create_dir(cache.join("plugins")).unwrap();
    std::fs::copy(&path, cache.join(plugin)).unwrap();
    machine.set_persist_dir(&cache);
    let mut presses = vec![
        (30, MrpKey::LeftSoft),
        (620, MrpKey::LeftSoft),
        (660, MrpKey::LeftSoft),
        (700, MrpKey::Ok),
        (740, MrpKey::LeftSoft),
        (800, MrpKey::RightSoft),
    ];
    presses.extend((850..=4900).step_by(40).map(|frame| (frame, MrpKey::Ok)));
    let tick = Duration::from_secs_f64(1.0 / FRAME_RATE);
    for frame in 0..4950 {
        for &(start, key) in &presses {
            if frame == start {
                machine.input_mut().press(key);
            } else if frame == start + 1 {
                machine.input_mut().release(key);
            }
        }
        machine.run_frame_at(tick * frame);
    }
    std::fs::remove_dir_all(cache).unwrap();
    let guest = machine.guest_ref().unwrap();
    assert!(
        guest.file_data("gsscsc/1001/task0.spt").is_some(),
        "first quest script never loaded"
    );
}
