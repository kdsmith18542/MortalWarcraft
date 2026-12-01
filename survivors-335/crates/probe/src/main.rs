//! 3.3.5a asset probe: DBC counts, one ADT, one M2 + skin, one BLP.
//!
//! Local spike only. Point it at a user-owned Warmane/3.3.5a client, or at the extracted
//! `/tmp/wow335-fixtures` set. Nothing here ships game data.

use std::fs;
use std::io::{Cursor, Read};
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use mortal_assets_335::Client;
use wow_adt::{parse_adt, ParsedAdt};
use wow_blp::parser::load_blp_from_buf;
use wow_dbc::wrath_tables::{
    area_table::AreaTable, chr_classes::ChrClasses, chr_races::ChrRaces, item::Item, map::Map,
    talent::Talent,
};
use wow_dbc::DbcTable;
use wow_m2::M2Model;
use wow_m2::skinning::{M2Skinner, SkinningOptions};

fn main() -> Result<()> {
    let mut client = None;
    let mut fixtures = PathBuf::from("/tmp/wow335-fixtures");
    let mut cache = PathBuf::from("/tmp/mortal-335-cache");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--client" => {
                i += 1;
                client = Some(Client::open(&args[i]).with_context(|| args[i].clone())?);
            }
            "--fixtures" => {
                i += 1;
                fixtures = PathBuf::from(&args[i]);
            }
            "--cache" => {
                i += 1;
                cache = PathBuf::from(&args[i]);
            }
            other => return Err(anyhow!("unknown argument {other}")),
        }
        i += 1;
    }
    fs::create_dir_all(&cache)?;

    println!("== DBC ==");
    match &mut client {
        Some(c) => {
            let classes: ChrClasses = c.dbc("DBFilesClient\\ChrClasses.dbc")?;
            let races: ChrRaces = c.dbc("DBFilesClient\\ChrRaces.dbc")?;
            let maps: Map = c.dbc("DBFilesClient\\Map.dbc")?;
            let talents: Talent = c.dbc("DBFilesClient\\Talent.dbc")?;
            let items: Item = c.dbc("DBFilesClient\\Item.dbc")?;
            let areas: AreaTable = c.dbc("DBFilesClient\\AreaTable.dbc")?;
            print_counts(
                classes.rows().len(),
                races.rows().len(),
                maps.rows().len(),
                talents.rows().len(),
                items.rows().len(),
                areas.rows().len(),
            );
            spell_header(&c.read("DBFilesClient\\Spell.dbc")?)?;
        }
        None => {
            let read = |name: &str| -> Result<Vec<u8>> {
                fs::read(fixtures.join(name)).with_context(|| name.to_string())
            };
            let classes: ChrClasses = read_dbc(&read("ChrClasses.dbc")?)?;
            let races: ChrRaces = read_dbc(&read("ChrRaces.dbc")?)?;
            let maps: Map = read_dbc(&read("Map.dbc")?)?;
            let talents: Talent = read_dbc(&read("Talent.dbc")?)?;
            let items: Item = read_dbc(&read("Item.dbc")?)?;
            let areas: AreaTable = read_dbc(&read("AreaTable.dbc")?)?;
            print_counts(
                classes.rows().len(),
                races.rows().len(),
                maps.rows().len(),
                talents.rows().len(),
                items.rows().len(),
                areas.rows().len(),
            );
            spell_header(&read("Spell.dbc")?)?;
        }
    }

    println!("== ADT ==");
    let adt = match &mut client {
        Some(c) => c
            .read("World\\Maps\\Azeroth\\Azeroth_30_48.adt")
            .ok()
            .or_else(|| c.read("World\\Maps\\Northrend\\Northrend_33_24.adt").ok()),
        None => fs::read(fixtures.join("Azeroth_30_48.adt")).ok(),
    };
    match adt {
        Some(bytes) => match parse_adt(&mut Cursor::new(bytes)) {
            Ok(ParsedAdt::Root(root)) => {
                println!(
                    "ADT root version={:?} chunks={} textures={} models={} wmos={}",
                    root.version,
                    root.terrain_chunk_count(),
                    root.texture_count(),
                    root.model_count(),
                    root.wmo_count()
                );
                for c in root.mcnk_chunks.iter().take(3) {
                    let heights = c.heights.as_ref().map(|h| &h.heights[..]).unwrap_or(&[]);
                    let (mn, mx) = heights
                        .iter()
                        .fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
                    let layers = c.layers.as_ref().map(|l| l.layers.len()).unwrap_or(0);
                    println!(
                        "chunk ix={} iy={} pos={:?} heights=[{mn:.2},{mx:.2}] layers={}",
                        c.header.index_x,
                        c.header.index_y,
                        c.header.position,
                        layers
                    );
                }
            }
            Ok(other) => println!("ADT parsed as non-root variant: {}", other.is_split()),
            Err(e) => println!("ADT parse error: {e}"),
        },
        None => println!("ADT missing (protected repack or no clean client)"),
    }

    println!("== M2 ==");
    let m2_name = "Character\\Human\\Male\\HumanMale.m2";
    let (m2_bytes, skin_bytes) = match &mut client {
        Some(c) => (
            c.read(m2_name).ok(),
            c.read("Character\\Human\\Male\\HumanMale00.skin").ok(),
        ),
        None => (
            fs::read(fixtures.join("HumanMale-hd.m2")).ok(),
            fs::read(fixtures.join("HumanMale00-hd.skin")).ok(),
        ),
    };
    match (m2_bytes, skin_bytes) {
        (Some(m2), Some(skin)) => {
            let dir = cache.join("HumanMale");
            fs::create_dir_all(&dir)?;
            fs::write(dir.join("HumanMale.m2"), &m2)?;
            fs::write(dir.join("HumanMale00.skin"), &skin)?;
            match M2Model::load(&dir.join("HumanMale.m2")) {
                Ok(m) => {
                    let m = m.model();
                    println!(
                        "M2 v{} verts={} bones={} anims={} textures={} materials={}",
                        m.header.version,
                        m.vertices.len(),
                        m.bones.len(),
                        m.animations.len(),
                        m.textures.len(),
                        m.materials.len()
                    );
                    for (i, b) in m.bones.iter().take(8).enumerate() {
                        println!(
                            "bone[{i}] parent={} pivot=({:.3},{:.3},{:.3}) flags={:#x}",
                            b.parent_bone,
                            b.pivot.x,
                            b.pivot.y,
                            b.pivot.z,
                            b.flags.bits()
                        );
                    }
                    let v0 = &m.vertices[0];
                    println!(
                        "v0 pos=({:.3},{:.3},{:.3}) bones={:?} weights={:?}",
                        v0.position.x, v0.position.y, v0.position.z,
                        v0.bone_indices, v0.bone_weights
                    );
                    let (mut umin, mut umax, mut vmin, mut vmax) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                    for v in &m.vertices {
                        umin = umin.min(v.tex_coords.x);
                        umax = umax.max(v.tex_coords.x);
                        vmin = vmin.min(v.tex_coords.y);
                        vmax = vmax.max(v.tex_coords.y);
                    }
                    println!(
                        "uv range u=[{umin:.3},{umax:.3}] v=[{vmin:.3},{vmax:.3}] v0=({:.3},{:.3})",
                        m.vertices[0].tex_coords.x, m.vertices[0].tex_coords.y
                    );
                    let (mut rmin, mut rmax) = ([f32::MAX; 3], [f32::MIN; 3]);
                    for v in &m.vertices {
                        for (k, c) in [v.position.x, v.position.y, v.position.z].iter().enumerate() {
                            rmin[k] = rmin[k].min(*c);
                            rmax[k] = rmax[k].max(*c);
                        }
                    }
                    println!("raw bbox min={rmin:?} max={rmax:?}");
                    for (i, a) in m.animations.iter().take(20).enumerate() {
                        println!(
                            "anim[{i}] id={} sub={} dur={} flags={:#x}",
                            a.animation_id, a.sub_animation_id, a.start_timestamp, a.flags
                        );
                    }
                    for (i, t) in m.textures.iter().enumerate() {
                        println!(
                            "texture[{i}] type={:?} flags={:?} file={:?}",
                            t.texture_type,
                            t.flags,
                            t.filename.string.to_string_lossy()
                        );
                    }
                    for (i, mt) in m.materials.iter().enumerate() {
                        println!(
                            "material[{i}] flags={} blend={:?}",
                            mt.flags.bits(), mt.blend_mode
                        );
                    }
                    let mut skinner = M2Skinner::new(&m.bones, SkinningOptions::default());
                    skinner.calculate_bind_pose();
                    let skinned = skinner.skin_vertices(&m.vertices);
                    let (mut smin, mut smax) = ([f32::MAX; 3], [f32::MIN; 3]);
                    for v in &skinned {
                        for (k, c) in [v.x, v.y, v.z].iter().enumerate() {
                            smin[k] = smin[k].min(*c);
                            smax[k] = smax[k].max(*c);
                        }
                    }
                    println!("skinned bbox min={smin:?} max={smax:?}");
                    println!(
                        "skinned v0=({:.3},{:.3},{:.3})",
                        skinned[0].x, skinned[0].y, skinned[0].z
                    );
                    match wow_m2::load_skin(&dir.join("HumanMale00.skin")) {
                        Ok(s) => {
                            use wow_m2::SkinFile as SF;
                            let (lookup, tris): (&[u16], &[u16]) = match &s {
                                SF::New(x) => (&x.indices, &x.triangles),
                                SF::Old(x) => (&x.indices, &x.triangles),
                            };
                        match &s {
                            SF::New(x) => dump_batches(m, &x.submeshes, &x.batches),
                            SF::Old(x) => dump_batches(m, &x.submeshes, &x.batches),
                        }
                        let max_t = tris.iter().copied().max().unwrap_or(0);
                        let max_l = lookup.iter().copied().max().unwrap_or(0);
                        println!(
                            "skin lookup_len={} triangles_len={} max_tri={} max_lookup={}",
                            lookup.len(),
                            tris.len(),
                            max_t,
                            max_l
                        );
                        // face sizes under both mappings: adjacent verts => small faces
                        let pos = |i: usize| {
                            let v = &m.vertices[i];
                            [v.position.x, v.position.y, v.position.z]
                        };
                        let edge = |a: [f32; 3], b: [f32; 3]| {
                            ((a[0] - b[0]).powi(2)
                                + (a[1] - b[1]).powi(2)
                                + (a[2] - b[2]).powi(2))
                            .sqrt()
                        };
                        for k in [0, 100, 1000] {
                            let t = [tris[3 * k] as usize, tris[3 * k + 1] as usize, tris[3 * k + 2] as usize];
                            let via_lookup = t.map(|x| lookup.get(x).copied().unwrap_or(0xFFFF) as usize);
                            let ok_l = via_lookup.iter().all(|&x| x < m.vertices.len());
                            let ok_d = t.iter().all(|&x| x < m.vertices.len());
                            let size = |idx: [usize; 3]| {
                                edge(pos(idx[0]), pos(idx[1]))
                                    + edge(pos(idx[1]), pos(idx[2]))
                                    + edge(pos(idx[2]), pos(idx[0]))
                            };
                            println!(
                                "tri[{k}] raw={t:?} lookup={via_lookup:?} ok_l={ok_l} ok_d={ok_d} size_direct={:.3} size_lookup={:.3}",
                                if ok_d { size(t) } else { -1.0 },
                                if ok_l { size(via_lookup) } else { -1.0 }
                            );
                        }
                    }
                        Err(e) => println!("skin parse error: {e}"),
                    }
                }
                Err(e) => println!("M2 parse error: {e}"),
                }
        }
        _ => println!("M2/skin missing"),
    }

    println!("== character textures ==");
    if let Some(c) = &mut client {
        let names = c.list();
        let matched: Vec<&String> = names
            .iter()
            .filter(|n| {
                let l = n.to_ascii_lowercase();
                l.starts_with("character\\human\\male\\") && l.ends_with(".blp")
            })
            .collect();
        println!("human male blps: {}", matched.len());
        let _ = &matched;
        for n in names.iter() {
            let l = n.to_ascii_lowercase();
            if l.contains("hair") || l.contains("eye") || l.contains("scalp") || l.contains("underwear") || l.contains("eyebrow") || l.contains("beard") {
                let _ = &l;
                println!("  {n}");
            }
        }
        for cand in [
            "Character\\Human\\Male\\HumanMaleSkin00_00.blp",
            "Character\\Human\\Male\\HumanMaleSkin00_01.blp",
            "Character\\Human\\Male\\HumanMaleSkin00_02.blp",
            "Character\\Human\\Male\\HumanMaleSkin00_00_hd.blp",
            "Character\\Human\\Male\\HumanMaleSkinHD00_00.blp",
            "Character\\Human\\Male\\HumanMaleFace00_00.blp",
            "Character\\Human\\Male\\HumanMaleHair00_00.blp",
            "Character\\BloodElf\\Female\\DeathKnightEyeGlow.blp",
            "Character\\Human\\Male\\HumanMale.m2",
            "Creature\\Wolf\\Wolf.m2",
            "Creature\\Kobold\\Kobold.m2",
            "Creature\\Sheep\\Sheep.m2",
        ] {
            println!("{cand} -> {}", c.contains(cand));
        }
    }

    println!("== texture dump ==");
    if let Some(c) = &mut client {
        for name in [
            "Character\\Human\\Male\\HumanMaleSkin00_00.blp",
            "Character\\Human\\Male\\HumanMaleSkin00_01.blp",
            "Character\\Human\\Male\\HumanMaleSkin00_02.blp",
        ] {
            if !c.contains(name) { println!("{name} missing"); continue; }
            let bytes = c.read(name)?;
            let blp = wow_blp::parser::load_blp_from_buf(&bytes)?;
            let img = wow_blp::convert::blp_to_image(&blp, 0)?;
            let out = format!("/tmp/blps/{}.png", name.rsplit('\\').next().unwrap());
            std::fs::create_dir_all("/tmp/blps")?;
            img.save(&out).with_context(|| out.clone())?;
            println!("{name} -> {out}");
        }
    }

    println!("== BLP ==");
    let blp = match &mut client {
        Some(c) => c
            .read("Interface\\Icons\\INV_Misc_QuestionMark.blp")
            .ok(),
        None => fs::read(fixtures.join("INV_Misc_QuestionMark.blp")).ok(),
    };
    match blp.and_then(|b| load_blp_from_buf(&b).ok()) {
        Some(image) => println!("BLP {}x{}", image.header.width, image.header.height),
        None => println!("BLP missing"),
    }
    Ok(())
}

fn read_dbc<T: DbcTable>(bytes: &[u8]) -> Result<T> {
    T::read(&mut Cursor::new(bytes)).context("parse DBC")
}

fn print_counts(c: usize, r: usize, m: usize, t: usize, i: usize, a: usize) {
    println!("classes={c} races={r} maps={m} talents={t} items={i} areas={a}");
}

fn spell_header(bytes: &[u8]) -> Result<()> {
    let mut head = [0u8; 20];
    bytes
        .get(..20)
        .ok_or_else(|| anyhow!("short Spell.dbc"))?
        .as_ref()
        .read_exact(&mut head)?;
    println!(
        "Spell magic={:?} records={} fields={} row={}B strings={}B",
        String::from_utf8_lossy(&head[..4]),
        u32::from_le_bytes(head[4..8].try_into().unwrap()),
        u32::from_le_bytes(head[8..12].try_into().unwrap()),
        u32::from_le_bytes(head[12..16].try_into().unwrap()),
        u32::from_le_bytes(head[16..20].try_into().unwrap()),
    );
    Ok(())
}

fn dump_batches(
    m: &wow_m2::M2Model,
    submeshes: &[wow_m2::skin::SkinSubmesh],
    batches: &[wow_m2::skin::SkinBatch],
) {
    println!(
        "skin submeshes={} batches={}",
        submeshes.len(),
        batches.len()
    );
    let mut seen = std::collections::BTreeMap::<u16, (usize, Vec<u16>)>::new();
    for b in batches {
        let e = seen.entry(b.texture_combo_index).or_default();
        e.0 += 1;
        e.1.push(b.skin_section_index);
    }
    for (combo, (count, subs)) in &seen {
        let tex = m
            .raw_data
            .texture_lookup_table
            .get(*combo as usize)
            .and_then(|t| m.textures.get(*t as usize))
            .map(|t| format!("{:?}:{:?}", t.texture_type, t.filename.string.to_string_lossy()));
        println!(
            "combo {combo}: {count} batches, tex={tex:?}, subs={:?}",
            &subs[..subs.len().min(8)]
        );
    }
    for (bi, b) in batches.iter().enumerate() {
        let tex_idx = m
            .raw_data
            .texture_lookup_table
            .get(b.texture_combo_index as usize)
            .copied();
        let tex = tex_idx
            .and_then(|t| m.textures.get(t as usize))
            .map(|t| {
                format!(
                    "{:?}:{:?}",
                    t.texture_type,
                    t.filename.string.to_string_lossy()
                )
            });
        if b.texture_combo_index == 0 && bi > 0 {
            continue;
        }
        println!(
            "batch[{bi}] sub={} layer={} texcount={} combo={} mat={} flags={:#x} shader={:#x} tex={tex:?}",
            b.skin_section_index, b.material_layer, b.texture_count,
            b.texture_combo_index, b.material_index, b.flags, b.shader_id
        );
    }
}
