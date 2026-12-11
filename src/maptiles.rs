//! Streams the game's own world map textures around the player.
//!
//! The menu map is a 41x41 grid of 256px tiles (`MENU_MapTile_Mxx_L0_XX_YY_flags`) at one pixel
//! per meter, with Y growing northwards. Every grid cell has a variant per combination of map
//! fragments; the game's `.mtmsk` lists which fragments touch each cell, and the variant named
//! after the fragments the player has, within that mask, is the cell as the world map shows it.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use crate::archive;
use crate::formats::{BinderEntry, Oodle, first_tpf_texture, read_binder};
use crate::reader::{Reader, invalid};

pub const TILE: usize = 256;
pub const WINDOW_TILES: usize = 3;
/// Células por lado do mapa do menu.
pub const MAP_CELLS: usize = 41;
/// Shown for cells with no texture, matching the map's unexplored parchment.
const EMPTY: [u8; 4] = [40, 34, 26, 255];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MapId {
    Overworld,
    Underground,
    LandOfShadow,
}

impl MapId {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "M00" => Some(Self::Overworld),
            "M01" => Some(Self::Underground),
            "M10" => Some(Self::LandOfShadow),
            _ => None,
        }
    }

    /// Map number stored in the game's beacon slots.
    pub fn menu_id(self) -> u8 {
        match self {
            Self::Overworld => 0,
            Self::Underground => 1,
            Self::LandOfShadow => 10,
        }
    }

    /// Map for Goblins' API uses layer 2 for the DLC, rather than its M10 map number.
    pub fn mfg_layer(self) -> u32 {
        match self {
            Self::Overworld => 0,
            Self::Underground => 1,
            Self::LandOfShadow => 2,
        }
    }
}

/// Converts an overworld-aligned position (meters, see `game.rs`) to menu map pixels, Y up.
/// Map cell (i, j) shows tile m60/m61_{i+28}_{j+24}_00, centers aligned.
pub fn map_pixel([x, z]: [f32; 2]) -> [f32; 2] {
    const HALF: f32 = TILE as f32 / 2.0;
    [x + HALF - 28.0 * TILE as f32, z + HALF - 24.0 * TILE as f32]
}

/// The inverse of `map_pixel` for the game's own world map coordinates, which run Y down
/// over the 41-cell map (checked against the player position the game keeps for its map).
pub fn from_game_map([x, y]: [f32; 2]) -> [f32; 2] {
    const HALF: f32 = TILE as f32 / 2.0;
    let y_up = 41.0 * TILE as f32 - y;
    [
        x - HALF + 28.0 * TILE as f32,
        y_up - HALF + 24.0 * TILE as f32,
    ]
}

/// Which window of the map to stitch around the player.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WindowKind {
    /// 3x3 cells at full resolution (1 m per pixel), for the minimap.
    Near,
    /// 9x9 cells at half resolution (2 m per pixel), for the expanded radar.
    Wide,
    /// O mapa inteiro (41x41 células) a 8 m por pixel, para o radar com zoom muito aberto.
    Whole,
}

impl WindowKind {
    pub const ALL: [WindowKind; 3] = [WindowKind::Near, WindowKind::Wide, WindowKind::Whole];

    pub const fn tiles(self) -> usize {
        match self {
            WindowKind::Near => WINDOW_TILES,
            WindowKind::Wide => 9,
            WindowKind::Whole => MAP_CELLS,
        }
    }

    /// Pixels per cell in the stitched image.
    pub const fn tile_pixels(self) -> usize {
        match self {
            WindowKind::Near => TILE,
            WindowKind::Wide => TILE / 2,
            WindowKind::Whole => TILE / 8,
        }
    }

    /// Side of the stitched image, in pixels.
    pub const fn pixels(self) -> usize {
        self.tiles() * self.tile_pixels()
    }

    /// Side of the window, in meters (map pixels at full resolution).
    pub const fn meters(self) -> f32 {
        (self.tiles() * TILE) as f32
    }

    pub fn index(self) -> usize {
        match self {
            WindowKind::Near => 0,
            WindowKind::Wide => 1,
            WindowKind::Whole => 2,
        }
    }
}

/// Map cells stitched into one RGBA image, rows top (north) first.
pub struct Window {
    pub kind: WindowKind,
    pub map: MapId,
    /// Grid cell of the window's south-west corner.
    pub origin: [i32; 2],
    pub rgba: Vec<u8>,
}

/// A window to load: the map, its south-west cell and the map fragments to show, one bit per
/// fragment as in the `.mtmsk` masks.
pub type Request = (MapId, [i32; 2], u32);

pub struct Loader {
    requests: Sender<(WindowKind, Request)>,
    // The render loop has to be Sync, which a bare Receiver isn't.
    windows: Mutex<Receiver<Window>>,
}

impl Loader {
    /// Starts reading the map archives on a background thread. If they can't be read the
    /// loader just never produces windows and the minimap stays a plain compass.
    pub fn spawn(game_dir: &Path) -> Self {
        let (requests, request_rx) = channel();
        let (window_tx, windows) = channel();
        let game_dir = game_dir.to_owned();
        std::thread::spawn(move || {
            let _ = serve(&game_dir, &request_rx, &window_tx);
        });
        Self {
            requests,
            windows: Mutex::new(windows),
        }
    }

    pub fn request(&self, kind: WindowKind, request: Request) {
        let _ = self.requests.send((kind, request));
    }

    /// The newest finished window of each kind.
    pub fn poll(&self) -> Vec<Window> {
        let mut latest: [Option<Window>; 3] = [None, None, None];
        for window in self.windows.lock().unwrap().try_iter() {
            let index = window.kind.index();
            latest[index] = Some(window);
        }
        latest.into_iter().flatten().collect()
    }
}

fn serve(
    game_dir: &Path,
    requests: &Receiver<(WindowKind, Request)>,
    windows: &Sender<Window>,
) -> io::Result<()> {
    let oodle = Oodle::load(&game_dir.join("oo2core_6_win64.dll"))?;
    let masks =
        read_masks(&oodle.decompress_dcx(
            &archive::open(game_dir, "/menu/71_maptile.mtmskbnd.dcx")?.read_all()?,
        )?)?;
    let tiles = index_tiles(read_binder(
        &archive::open(game_dir, "/menu/71_maptile.tpfbhd")?.read_all()?,
    )?);
    let mut bdt = archive::open(game_dir, "/menu/71_maptile.tpfbdt")?;
    // Decoded cells per kind, already at that kind's resolution.
    let mut decoded: [HashMap<(MapId, [i32; 2], u32), Vec<u8>>; 3] =
        [HashMap::new(), HashMap::new(), HashMap::new()];

    while let Ok(first) = requests.recv() {
        // Only the newest request of each kind matters once the player has moved on.
        let mut pending: [Option<Request>; 3] = [None, None, None];
        pending[first.0.index()] = Some(first.1);
        while let Ok((kind, newer)) = requests.try_recv() {
            pending[kind.index()] = Some(newer);
        }
        for kind in WindowKind::ALL {
            let Some((map, origin, fragments)) = pending[kind.index()] else {
                continue;
            };
            let n = kind.tiles() as i32;
            let cache = &mut decoded[kind.index()];
            // Only the window's cells (plus one around it) stay in memory.
            cache.retain(|&(m, [x, y], _), _| {
                m == map
                    && (origin[0] - 1..=origin[0] + n).contains(&x)
                    && (origin[1] - 1..=origin[1] + n).contains(&y)
            });

            let cell_px = kind.tile_pixels();
            let side = kind.pixels();
            let mut rgba = vec![0u8; side * side * 4];
            for dy in 0..kind.tiles() {
                for dx in 0..kind.tiles() {
                    let cell = [origin[0] + dx as i32, origin[1] + dy as i32];
                    let variant = masks.get(&(map, cell)).copied().unwrap_or(0) & fragments;
                    let key = (map, cell, variant);
                    let tile = match cache.entry(key) {
                        Entry::Occupied(tile) => tile.into_mut(),
                        Entry::Vacant(slot) => {
                            let full = match tiles.get(&key) {
                                // One unreadable tile must not stop the map for the session.
                                Some(entry) => bdt
                                    .read_at(entry.offset, entry.size)
                                    .and_then(|dcx| decode_tile(&oodle, &dcx))
                                    .unwrap_or_else(|_| EMPTY.repeat(TILE * TILE)),
                                None => EMPTY.repeat(TILE * TILE),
                            };
                            slot.insert(if cell_px == TILE { full } else { downscale(&full, cell_px) })
                        }
                    };
                    // Cells stack northwards, image rows go southwards.
                    let top = (kind.tiles() - 1 - dy) * cell_px;
                    for row in 0..cell_px {
                        let at = ((top + row) * side + dx * cell_px) * 4;
                        rgba[at..at + cell_px * 4]
                            .copy_from_slice(&tile[row * cell_px * 4..(row + 1) * cell_px * 4]);
                    }
                }
            }
            if windows.send(Window { kind, map, origin, rgba }).is_err() {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Reduz uma imagem TILE x TILE RGBA para `size` x `size`, pela média de cada bloco.
fn downscale(full: &[u8], size: usize) -> Vec<u8> {
    let factor = TILE / size;
    let count = (factor * factor) as u32;
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            for c in 0..4 {
                let mut sum = 0u32;
                for dy in 0..factor {
                    for dx in 0..factor {
                        sum += u32::from(full[((y * factor + dy) * TILE + x * factor + dx) * 4 + c]);
                    }
                }
                out[(y * size + x) * 4 + c] = (sum / count) as u8;
            }
        }
    }
    out
}

/// Reads `<MapTileMask id="..." mask="..."/>` entries, where id is level*10000 + x*100 + y.
fn read_masks(bnd: &[u8]) -> io::Result<HashMap<(MapId, [i32; 2]), u32>> {
    let mut masks = HashMap::new();
    for entry in read_binder(bnd)? {
        let Some(map) = entry
            .name
            .rsplit('\\')
            .next()
            .and_then(|f| f.get(13..16))
            .and_then(MapId::from_name)
        else {
            continue;
        };
        let xml =
            String::from_utf8_lossy(Reader(bnd).bytes(entry.offset, entry.size)?).into_owned();
        for line in xml.lines() {
            let (Some(id), Some(mask)) = (attribute(line, "id"), attribute(line, "mask")) else {
                continue;
            };
            if id < 10000 {
                masks.insert((map, [(id / 100) as i32, (id % 100) as i32]), mask);
            }
        }
    }
    Ok(masks)
}

fn attribute(line: &str, name: &str) -> Option<u32> {
    let start = line.find(&format!(" {name}=\""))? + name.len() + 3;
    line[start..].split('"').next()?.parse().ok()
}

/// Every L0 cell variant, by map, cell and the fragments it shows.
fn index_tiles(entries: Vec<BinderEntry>) -> HashMap<(MapId, [i32; 2], u32), BinderEntry> {
    let mut tiles = HashMap::new();
    for entry in entries {
        // e.g. 71_MapTile\MENU_MapTile_M00_L0_12_31_00000100.tpf.dcx
        let Some(stem) = entry
            .name
            .rsplit('\\')
            .next()
            .and_then(|f| f.strip_suffix(".tpf.dcx"))
        else {
            continue;
        };
        let parts: Vec<&str> = stem.split('_').collect();
        let [_, _, map, "L0", x, y, flags] = parts[..] else {
            continue;
        };
        let (Some(map), Ok(x), Ok(y), Ok(flags)) = (
            MapId::from_name(map),
            x.parse(),
            y.parse(),
            u32::from_str_radix(flags, 16),
        ) else {
            continue;
        };
        tiles.insert((map, [x, y], flags), entry);
    }
    tiles
}

fn decode_tile(oodle: &Oodle, dcx: &[u8]) -> io::Result<Vec<u8>> {
    let tpf = oodle.decompress_dcx(dcx)?;
    let dds = Reader(first_tpf_texture(&tpf)?);
    let (height, width) = (dds.u32(0xC)? as usize, dds.u32(0x10)? as usize);
    if (width, height) != (TILE, TILE) {
        return Err(invalid("unexpected map tile size"));
    }
    let mut pixels = vec![0u32; TILE * TILE];
    let result = match (dds.bytes(0x54, 4)?, dds.u32(0x80)?) {
        // DXGI_FORMAT_BC7_UNORM(_SRGB)
        (b"DX10", 98 | 99) => texture2ddecoder::decode_bc7(&dds.0[0x94..], TILE, TILE, &mut pixels),
        (b"DXT1", _) => texture2ddecoder::decode_bc1(&dds.0[0x80..], TILE, TILE, &mut pixels),
        _ => return Err(invalid("unsupported map tile format")),
    };
    result.map_err(invalid)?;
    // The decoder packs BGRA; textures are uploaded as RGBA.
    Ok(pixels
        .iter()
        .flat_map(|p| {
            let [b, g, r, a] = p.to_le_bytes();
            [r, g, b, a]
        })
        .collect())
}
