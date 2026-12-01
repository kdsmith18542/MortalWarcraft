use std::io::Cursor;

use mortal_assets_335::Client;
use wow_adt::{parse_adt, ParsedAdt, RootAdt};

const CLIENT_ROOT: &str = "/media/keith/Data2/warmane-335/World of Warcraft 3.3.5a";
const TILES: &[(u32, u32)] = &[(30, 48), (31, 49), (31, 48), (30, 49), (29, 48)];

fn resolve_wmo(root: &RootAdt, name_id: u32) -> String {
    // name_id indexes MWID (wmo_indices); each entry is a byte offset into MWMO blob.
    // Reconstruct filename by matching cumulative offset.
    if (name_id as usize) < root.wmo_indices.len() {
        let off = root.wmo_indices[name_id as usize];
        let mut cur: u32 = 0;
        for f in &root.wmos {
            if cur == off {
                return f.clone();
            }
            cur += f.len() as u32 + 1;
        }
        // Fallthrough to direct index below if offset match failed.
    }
    if (name_id as usize) < root.wmos.len() {
        return root.wmos[name_id as usize].clone();
    }
    format!("<invalid name_id={name_id} wmos={} indices={}>", root.wmos.len(), root.wmo_indices.len())
}

fn is_goldshire_inn(name: &str) -> bool {
    name.to_ascii_lowercase().contains("goldshireinn")
}

fn main() -> anyhow::Result<()> {
    let mut client = Client::open(CLIENT_ROOT)?;
    for (tx, ty) in TILES {
        let path = format!("World\\Maps\\Azeroth\\Azeroth_{tx}_{ty}.adt");
        println!("=== TILE {tx}_{ty} : {path} ===");
        let bytes = match client.read(&path) {
            Ok(b) => b,
            Err(e) => {
                println!("READ FAILED: {e}");
                continue;
            }
        };
        println!("bytes={}", bytes.len());
        let parsed = parse_adt(&mut Cursor::new(bytes))?;
        match parsed {
            ParsedAdt::Root(root) => {
                println!(
                    "counts: textures={} models={} wmos={} doodad_placements={} wmo_placements={} version={:?} mcnk={}",
                    root.texture_count(),
                    root.model_count(),
                    root.wmo_count(),
                    root.doodad_placements.len(),
                    root.wmo_placements.len(),
                    root.version,
                    root.terrain_chunk_count(),
                );
                println!("--- MWMO list ({} entries) ---", root.wmos.len());
                for (i, w) in root.wmos.iter().enumerate() {
                    let off = root.wmo_indices.get(i).copied().map(|o| o.to_string()).unwrap_or_else(|| "-".to_string());
                    println!("mwmo[{i}] off={off} : {w}");
                }
                println!("--- WMO placements ({} total), non-Inn first ---", root.wmo_placements.len());
                // Partition: non-Inn first, Inn last with marker.
                let mut indexed: Vec<(usize, String)> = Vec::new();
                for (i, p) in root.wmo_placements.iter().enumerate() {
                    indexed.push((i, resolve_wmo(&root, p.name_id)));
                }
                // Print non-inn
                for (i, name) in &indexed {
                    if is_goldshire_inn(name) {
                        continue;
                    }
                    let p = &root.wmo_placements[*i];
                    println!(
                        "wmo[{i}] name_id={} name=\"{name}\" pos=[{:.3},{:.3},{:.3}] rot=[{:.3},{:.3},{:.3}] scale={:.6} (raw={}) flags={} doodad_set={} name_set={} unique_id={}",
                        p.name_id,
                        p.position[0], p.position[1], p.position[2],
                        p.rotation[0], p.rotation[1], p.rotation[2],
                        p.get_scale(),
                        p.scale,
                        p.flags,
                        p.doodad_set,
                        p.name_set,
                        p.unique_id,
                    );
                }
                // Print inn last with marker
                for (i, name) in &indexed {
                    if !is_goldshire_inn(name) {
                        continue;
                    }
                    let p = &root.wmo_placements[*i];
                    println!(
                        "wmo[{i}] *** GoldshireInn *** name_id={} name=\"{name}\" pos=[{:.3},{:.3},{:.3}] rot=[{:.3},{:.3},{:.3}] scale={:.6} (raw={}) flags={} doodad_set={} name_set={} unique_id={}",
                        p.name_id,
                        p.position[0], p.position[1], p.position[2],
                        p.rotation[0], p.rotation[1], p.rotation[2],
                        p.get_scale(),
                        p.scale,
                        p.flags,
                        p.doodad_set,
                        p.name_set,
                        p.unique_id,
                    );
                }
            }
            other => {
                println!("NON-ROOT variant: file_type={:?} version={:?} is_split={}", other.file_type(), other.version(), other.is_split());
            }
        }
        println!();
    }
    Ok(())
}
