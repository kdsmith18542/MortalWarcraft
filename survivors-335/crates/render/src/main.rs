//! First 3.3.5a render spike: load a real WotLK M2 + skin, bind a body texture and
//! play one skeletal animation in Bevy. No terrain yet — this proves the asset,
//! mesh and animation path on a user-owned client.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use mortal_assets_335::Client;
use wow_m2::{load_skin, M2Model, SkinFile};

mod blp;
mod terrain;

use crate::blp::load_blp_image;

#[derive(Resource)]
struct Loaded {
    meshes: Vec<BatchMesh>,
    textures: Vec<Option<Image>>,
    name: String,
    clip: AnimClip,
    bind_positions: Vec<Vec3>,
    bind_normals: Vec<Vec3>,
    bone_indices: Vec<[u8; 4]>,
    bone_weights: Vec<[u8; 4]>,
    fit: Fit,
}

#[derive(Resource)]
struct BodyMeshes(Vec<Handle<Mesh>>);

struct BatchMesh {
    mesh: Mesh,
    slot: TexSlot,
    glow: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum TexSlot {
    Body,
    Glow,
}

#[derive(Clone, Copy)]
struct Fit {
    center: Vec3,
    min_y: f32,
    scale: f32,
}

struct AnimClip {
    bones: Vec<AnimBone>,
    duration_ms: u32,
    id: u16,
    sub: u16,
}

struct AnimBone {
    pivot: Vec3,
    parent: i32,
    translation: VecTrack,
    rotation: QuatTrack,
    scale: VecTrack,
}

#[derive(Default)]
struct VecTrack {
    times: Vec<u32>,
    values: Vec<Vec3>,
}

#[derive(Default)]
struct QuatTrack {
    times: Vec<u32>,
    values: Vec<Quat>,
}

impl VecTrack {
    fn sample(&self, t: u32, default: Vec3) -> Vec3 {
        sample_keyframes(&self.times, &self.values, t, default, |a, b, f| a.lerp(b, f))
    }
}

impl QuatTrack {
    fn sample(&self, t: u32, default: Quat) -> Quat {
        sample_keyframes(&self.times, &self.values, t, default, |a, b, f| a.slerp(b, f))
    }
}

fn sample_keyframes<T: Copy>(
    times: &[u32],
    values: &[T],
    t: u32,
    default: T,
    blend: impl Fn(T, T, f32) -> T,
) -> T {
    if times.len() < 2 || values.len() < times.len() {
        return values.first().copied().unwrap_or(default);
    }
    if t <= times[0] {
        return values[0];
    }
    if t >= times[times.len() - 1] {
        return values[times.len() - 1];
    }
    let i = match times.binary_search(&t) {
        Ok(i) => return values[i],
        Err(i) => i,
    };
    let (t0, t1) = (times[i - 1], times[i]);
    let alpha = (t - t0) as f32 / (t1 - t0).max(1) as f32;
    blend(values[i - 1], values[i], alpha)
}

fn main() -> Result<()> {
    let mut client = None;
    let mut model = "Character\\Human\\Male\\HumanMale.m2".to_string();
    let mut cache = PathBuf::from("/tmp/mortal-335-cache");
    let mut anim_id = 0u16;
    let mut adt = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--client" => {
                i += 1;
                client = Some(Client::open(&args[i]).with_context(|| args[i].clone())?);
            }
            "--model" => {
                i += 1;
                model = args[i].clone();
            }
            "--cache" => {
                i += 1;
                cache = PathBuf::from(&args[i]);
            }
            "--anim" => {
                i += 1;
                anim_id = args[i].parse().context("--anim expects an animation id")?;
            }
            "--adt" => {
                i += 1;
                adt = Some(args[i].clone());
            }
            other => return Err(anyhow!("unknown argument {other}")),
        }
        i += 1;
    }
    let mut client = client.ok_or_else(|| anyhow!("--client PATH is required"))?;
    if let Some(path) = adt {
        return terrain::run(&mut client, &path);
    }
    fs::create_dir_all(&cache)?;
    let loaded = load_model(client, &model, &cache, anim_id)?;

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Mortal Survivors 3.3.5a — {}", loaded.name),
                resolution: bevy::window::WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.04, 0.045, 0.06)))
        .insert_resource(loaded)
        .add_systems(Startup, setup)
        .add_systems(Update, animate)
        .run();
    Ok(())
}

fn load_model(
    mut client: Client,
    model: &str,
    cache: &Path,
    anim_id: u16,
) -> Result<Loaded> {
    let m2 = client.read(model).with_context(|| model.to_string())?;
    let base = model.trim_end_matches(".m2").trim_end_matches(".M2");
    let skin_name = format!("{base}00.skin");
    let skin = client
        .read(&skin_name)
        .with_context(|| skin_name.clone())?;

    let model_path = model.to_string();
    let dir = cache.join("model");
    fs::create_dir_all(&dir)?;
    let file = base.rsplit('\\').next().unwrap_or("model");
    let m2_path = dir.join(format!("{file}.m2"));
    let skin_path = dir.join(format!("{file}00.skin"));
    fs::write(&m2_path, &m2)?;
    fs::write(&skin_path, &skin)?;

    let format = M2Model::load(&m2_path).with_context(|| "M2 parse")?;
    let model_data = format.model();
    let skin_file = load_skin(&skin_path).with_context(|| "skin parse")?;
    let (lookup, triangles) = match &skin_file {
        SkinFile::New(s) => (&s.indices, &s.triangles),
        SkinFile::Old(s) => (&s.indices, &s.triangles),
    };
    let indices: Vec<u32> = triangles
        .iter()
        .map(|&t| lookup.get(t as usize).copied().unwrap_or(t) as u32)
        .collect();
    let batches: Vec<(u16, u16, u16)> = match &skin_file {
        SkinFile::New(s) => batch_specs(&s.submeshes, &s.batches),
        SkinFile::Old(s) => batch_specs(&s.submeshes, &s.batches),
    };

    // WoW models are Z-up (X north, Y west, Z up); Bevy is Y-up right-handed.
    // Map (x, y, z) -> (-y, z, -x) so up stays up and handedness is preserved.
    // Raw M2 positions are already bind-pose model space; animation skinning is
    // applied later against these bind positions.
    let to_bevy = |p: Vec3| Vec3::new(-p.y, p.z, -p.x);
    // Keep bind vertices in WoW space: bone pivots and animation tracks live in
    // that space, so skinning must happen there before the axis remap.
    let bind_positions: Vec<Vec3> = model_data
        .vertices
        .iter()
        .map(|v| Vec3::new(v.position.x, v.position.y, v.position.z))
        .collect();
    let bind_normals: Vec<Vec3> = model_data
        .vertices
        .iter()
        .map(|v| Vec3::new(v.normal.x, v.normal.y, v.normal.z))
        .collect();
    let folded_positions: Vec<Vec3> = bind_positions.iter().map(|p| to_bevy(*p)).collect();
    let uvs: Vec<[f32; 2]> = model_data
        .vertices
        .iter()
        .map(|v| [v.tex_coords.x, v.tex_coords.y])
        .collect();
    let bone_indices: Vec<[u8; 4]> = model_data.vertices.iter().map(|v| v.bone_indices).collect();
    let bone_weights: Vec<[u8; 4]> = model_data.vertices.iter().map(|v| v.bone_weights).collect();

    // Replaceable body textures have no filename in the M2; 3.3.5a resolves
    // them via CharSections. For the spike, try the standard naming scheme
    // next to the model, then fall back to any hardcoded texture.
    let texture = load_character_texture(&mut client, model_data, &model_path)?;

    // Center the model horizontally and put its feet on the ground for the camera.
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in &folded_positions {
        min = min.min(*p);
        max = max.max(*p);
    }
    let center = (min + max) * 0.5;
    let height = (max.y - min.y).max(0.1);
    let fit = Fit {
        center,
        min_y: min.y,
        scale: 2.0 / height,
    };
    let fitted: Vec<[f32; 3]> = folded_positions
        .iter()
        .map(|p| fit_to_scene(*p, fit).to_array())
        .collect();

    let clip = build_clip(&m2, model_data, anim_id)?;
    println!(
        "{}: v{} verts={} tris={} bones={} anims={} clip=id{} sub{} {:.1}s",
        model_data.name.as_deref().unwrap_or(file),
        model_data.header.version,
        bind_positions.len(),
        indices.len() / 3,
        model_data.bones.len(),
        model_data.animations.len(),
        clip.id,
        clip.sub,
        clip.duration_ms as f32 / 1000.0
    );

    let bevy_normals: Vec<[f32; 3]> = bind_normals
        .iter()
        .map(|n| Vec3::new(-n.y, n.z, -n.x).to_array())
        .collect();
    let glow = load_glow_texture(&mut client, model_data)?;
    let mut batch_meshes = Vec::new();
    for (start, count, combo) in batches {
        // Texture combo 2 is the item/armor geoset (belt, bracers, boots).
        // Nothing is equipped in this spike, so leave it hidden.
        if combo == 2 {
            continue;
        }
        let start = start as usize;
        let count = count as usize;
        let Some(slice) = triangles.get(start..start + count) else {
            continue;
        };
        let indices: Vec<u32> = slice
            .iter()
            .map(|&t| lookup.get(t as usize).copied().unwrap_or(t) as u32)
            .collect();
        if indices.is_empty() {
            continue;
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, fitted.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, bevy_normals.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs.clone());
        mesh.insert_indices(Indices::U32(indices));
        batch_meshes.push(BatchMesh {
            mesh,
            slot: if combo == 3 { TexSlot::Glow } else { TexSlot::Body },
            glow: combo == 3,
        });
    }
    println!("batches rendered: {}", batch_meshes.len());

    Ok(Loaded {
        meshes: batch_meshes,
        textures: vec![texture, glow],
        name: model_path,
        clip,
        bind_positions,
        bind_normals,
        bone_indices,
        bone_weights,
        fit,
    })
}

fn batch_specs(
    submeshes: &[wow_m2::skin::SkinSubmesh],
    batches: &[wow_m2::skin::SkinBatch],
) -> Vec<(u16, u16, u16)> {
    batches
        .iter()
        .filter_map(|b| {
            let sub = submeshes.get(b.skin_section_index as usize)?;
            Some((sub.triangle_start, sub.triangle_count, b.texture_combo_index))
        })
        .collect()
}

fn load_glow_texture(
    client: &mut Client,
    m2: &wow_m2::M2Model,
) -> Result<Option<Image>> {
    for t in &m2.textures {
        let path = t.filename.string.to_string_lossy();
        if path.is_empty() || !client.contains(&path) {
            continue;
        }
        if let Some(image) = load_blp_image(client, &path)? {
            return Ok(Some(image));
        }
    }
    Ok(None)
}


fn fit_to_scene(p: Vec3, fit: Fit) -> Vec3 {
    Vec3::new(
        (p.x - fit.center.x) * fit.scale,
        (p.y - fit.min_y) * fit.scale,
        (p.z - fit.center.z) * fit.scale,
    )
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    loaded: Res<Loaded>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.2, 4.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.0, 6.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let body_tex = loaded.textures[0].clone().map(|t| images.add(t));
    let glow_tex = loaded.textures.get(1).cloned().flatten().map(|t| images.add(t));
    let mut handles = Vec::new();
    for batch in &loaded.meshes {
        let mesh = meshes.add(batch.mesh.clone());
        handles.push(mesh.clone());
        let texture = match batch.slot {
            TexSlot::Body => body_tex.clone(),
            TexSlot::Glow => glow_tex.clone(),
        };
        let has_texture = texture.is_some();
        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: if has_texture {
                    Color::WHITE
                } else {
                    Color::srgb(0.78, 0.70, 0.62)
                },
                base_color_texture: texture,
                perceptual_roughness: 0.75,
                cull_mode: Some(Face::Back),
                alpha_mode: if batch.glow {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                unlit: batch.glow,
                ..default()
            })),
            Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        ));
    }
    commands.insert_resource(BodyMeshes(handles));
    println!("rendering {}", loaded.name);
}

fn animate(
    time: Res<Time>,
    loaded: Res<Loaded>,
    body: Res<BodyMeshes>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if loaded.clip.duration_ms == 0 {
        return;
    }
    let t = match std::env::var("FREEZE_MS") {
        Ok(v) => v.parse::<u32>().unwrap_or(0),
        Err(_) => (time.elapsed().as_millis() as u32) % loaded.clip.duration_ms,
    };
    let globals = bone_globals(&loaded.clip, t);
    let n = loaded.bind_positions.len();
    let mut positions = Vec::with_capacity(n);
    let mut normals = Vec::with_capacity(n);
    for i in 0..n {
        let bind_pos = loaded.bind_positions[i];
        let bind_normal = loaded.bind_normals[i];
        let mut pos = Vec3::ZERO;
        let mut nrm = Vec3::ZERO;
        let mut total = 0.0f32;
        for k in 0..4 {
            let w = loaded.bone_weights[i][k] as f32 / 255.0;
            if w <= 0.0 {
                continue;
            }
            let Some(matrix) = globals.get(loaded.bone_indices[i][k] as usize) else {
                continue;
            };
            pos += w * matrix.transform_point3(bind_pos);
            nrm += w * matrix.transform_vector3(bind_normal);
            total += w;
        }
        let (pos, nrm) = if total > 0.0 {
            (pos / total, nrm.normalize_or_zero())
        } else {
            (bind_pos, bind_normal)
        };
        let folded = Vec3::new(-pos.y, pos.z, -pos.x);
        positions.push(fit_to_scene(folded, loaded.fit).to_array());
        normals.push(Vec3::new(-nrm.y, nrm.z, -nrm.x).to_array());
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if std::env::var("DEBUG_FRAME").is_ok() {
            println!("globals[0..4]={:?}", &globals[..4.min(globals.len())]);
            let (mut mn, mut mx) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            let mut max_disp = 0.0f32;
            let mut far = 0usize;
            for i in 0..n {
                let folded = positions[i];
                let p = Vec3::from_array(folded);
                mn = mn.min(p);
                mx = mx.max(p);
                let disp = (p - fit_to_scene(
                    Vec3::new(-loaded.bind_positions[i].y, loaded.bind_positions[i].z, -loaded.bind_positions[i].x),
                    loaded.fit,
                )).length();
                max_disp = max_disp.max(disp);
                if disp > 0.5 { far += 1; }
            }
            println!(
                "skinned bbox(min={mn:?} max={mx:?}) max_disp={max_disp:.3} far_verts={far}",
            );
        }
    });
    for handle in &body.0 {
        if let Some(mesh) = meshes.get_mut(handle) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals.clone());
        }
    }
}

fn bone_globals(clip: &AnimClip, t: u32) -> Vec<Mat4> {
    let mut out = vec![Mat4::IDENTITY; clip.bones.len()];
    let mut done = vec![false; clip.bones.len()];
    for i in 0..clip.bones.len() {
        compute_bone(i, clip, t, &mut out, &mut done);
    }
    out
}

fn compute_bone(i: usize, clip: &AnimClip, t: u32, out: &mut [Mat4], done: &mut [bool]) -> Mat4 {
    if done[i] {
        return out[i];
    }
    let bone = &clip.bones[i];
    let parent = if bone.parent >= 0 && (bone.parent as usize) < clip.bones.len() {
        compute_bone(bone.parent as usize, clip, t, out, done)
    } else {
        Mat4::IDENTITY
    };
    let skip_rot = std::env::var("SKIP_ROT").is_ok();
    let skip_ts = std::env::var("SKIP_TS").is_ok();
    let translation = if skip_ts {
        Vec3::ZERO
    } else {
        bone.translation.sample(t, Vec3::ZERO)
    };
    let rotation = if skip_rot {
        Quat::IDENTITY
    } else {
        bone.rotation.sample(t, Quat::IDENTITY)
    };
    let scale = if skip_ts {
        Vec3::ONE
    } else {
        bone.scale.sample(t, Vec3::ONE)
    };
    let local = Mat4::from_translation(bone.pivot + translation)
        * Mat4::from_quat(rotation)
        * Mat4::from_scale(scale)
        * Mat4::from_translation(-bone.pivot);
    let global = parent * local;
    out[i] = global;
    done[i] = true;
    global
}

fn build_clip(m2_bytes: &[u8], m2: &wow_m2::M2Model, anim_id: u16) -> Result<AnimClip> {
    let index = m2
        .animations
        .iter()
        .position(|a| a.animation_id == anim_id && a.sub_animation_id == 0)
        .or_else(|| m2.animations.iter().position(|a| a.animation_id == anim_id))
        .unwrap_or(0);
    let animation = m2
        .animations
        .get(index)
        .ok_or_else(|| anyhow!("model has no animations"))?;
    let mut duration = animation.start_timestamp.max(1);
    let mut bones = Vec::with_capacity(m2.bones.len());
    for bone in &m2.bones {
        let translation = resolve_vec3(m2_bytes, &bone.translation, index);
        let rotation = resolve_quat(m2_bytes, &bone.rotation, index);
        let scale = resolve_vec3(m2_bytes, &bone.scale, index);
        for track in [
            translation.times.last().copied(),
            rotation.times.last().copied(),
            scale.times.last().copied(),
        ]
        .into_iter()
        .flatten()
        {
            duration = duration.max(track);
        }
        if std::env::var("TRACK_DEBUG").is_ok() && bones.len() < 12 {
            let tmin = translation.values.first().copied().unwrap_or_default();
            let tmax = translation.values.last().copied().unwrap_or_default();
            let smin = scale.values.first().copied().unwrap_or(Vec3::ONE);
            let smax = scale.values.last().copied().unwrap_or(Vec3::ONE);
            println!(
                "bone {} times t={} r={} s={} vals t={} r={} s={} tr_first={:?} tr_last={:?} sc_first={:?} sc_last={:?}",
                bones.len(),
                translation.times.len(),
                rotation.times.len(),
                scale.times.len(),
                translation.values.len(),
                rotation.values.len(),
                scale.values.len(),
                tmin, tmax, smin, smax
            );
        }
        bones.push(AnimBone {
            pivot: Vec3::new(bone.pivot.x, bone.pivot.y, bone.pivot.z),
            parent: bone.parent_bone as i32,
            translation,
            rotation,
            scale,
        });
    }
    let mut worst_t = (0usize, 0f32);
    let mut worst_s = (0usize, 0f32);
    let mut bad_quat = 0usize;
    for (i, b) in bones.iter().enumerate() {
        for v in &b.translation.values {
            if v.length() > worst_t.1 {
                worst_t = (i, v.length());
            }
        }
        for v in &b.scale.values {
            let dev = (*v - Vec3::ONE).length();
            if dev > worst_s.1 {
                worst_s = (i, dev);
            }
        }
        for q in &b.rotation.values {
            if !q.is_finite() {
                bad_quat += 1;
            }
        }
    }
    println!(
        "worst translation bone {} |t|={:.3}; worst scale bone {} dev={:.3}; bad_quats={}",
        worst_t.0, worst_t.1, worst_s.0, worst_s.1, bad_quat
    );
    println!(
        "clip: id={} sub={} duration={}ms bones_with_tracks={}",
        animation.animation_id,
        animation.sub_animation_id,
        duration,
        bones
            .iter()
            .filter(|b| !b.rotation.times.is_empty())
            .count()
    );
    Ok(AnimClip {
        bones,
        duration_ms: duration,
        id: animation.animation_id,
        sub: animation.sub_animation_id,
    })
}

fn inner_array(bytes: &[u8], count: u32, offset: u32, anim: usize) -> Option<(u32, u32)> {
    if anim as u32 >= count {
        return None;
    }
    let at = offset as usize + anim * 8;
    let inner_count = read_u32(bytes, at)?;
    let inner_offset = read_u32(bytes, at + 4)?;
    if inner_count == 0 {
        None
    } else {
        Some((inner_count, inner_offset))
    }
}

fn resolve_times(bytes: &[u8], count: u32, offset: u32, anim: usize) -> Vec<u32> {
    let Some((n, off)) = inner_array(bytes, count, offset, anim) else {
        return Vec::new();
    };
    (0..n as usize)
        .map_while(|k| read_u32(bytes, off as usize + k * 4))
        .collect()
}

fn resolve_vec3(bytes: &[u8], track: &wow_m2::chunks::m2_track::M2TrackVec3, anim: usize) -> VecTrack {
    let Some((n, off)) = inner_array(
        bytes,
        track.values.count,
        track.values.offset,
        anim,
    ) else {
        return VecTrack::default();
    };
    let times = resolve_times(
        bytes,
        track.timestamps.count,
        track.timestamps.offset,
        anim,
    );
    let values = (0..n as usize)
        .map_while(|k| {
            let at = off as usize + k * 12;
            Some(Vec3::new(
                read_f32(bytes, at)?,
                read_f32(bytes, at + 4)?,
                read_f32(bytes, at + 8)?,
            ))
        })
        .collect();
    VecTrack { times, values }
}

fn resolve_quat(bytes: &[u8], track: &wow_m2::chunks::m2_track::M2TrackQuat, anim: usize) -> QuatTrack {
    let Some((n, off)) = inner_array(
        bytes,
        track.values.count,
        track.values.offset,
        anim,
    ) else {
        return QuatTrack::default();
    };
    let times = resolve_times(
        bytes,
        track.timestamps.count,
        track.timestamps.offset,
        anim,
    );
    // M2CompQuat: four *unsigned* 16-bit components centered on 32767
    // (identity = 32767,32767,32767,65535). Values are (u16 - 32767) / 32767.
    let mut values = Vec::new();
    let (mut min_len, mut max_len) = (f32::MAX, 0.0f32);
    let mut first_raw = None;
    for k in 0..n as usize {
        let at = off as usize + k * 8;
        let Some(x) = read_u16(bytes, at) else { break };
        let Some(y) = read_u16(bytes, at + 2) else { break };
        let Some(z) = read_u16(bytes, at + 4) else { break };
        let Some(w) = read_u16(bytes, at + 6) else { break };
        let conv = |v: u16| (v as f32 - 32767.0) / 32767.0;
        let raw = Vec4::new(conv(x), conv(y), conv(z), conv(w));
        let len = raw.length();
        min_len = min_len.min(len);
        max_len = max_len.max(len);
        if first_raw.is_none() {
            first_raw = Some(raw);
        }
        values.push(Quat::from_xyzw(raw.x, raw.y, raw.z, raw.w).normalize());
    }
    if std::env::var("QUAT_DEBUG").is_ok() && !values.is_empty() {
        println!(
            "quat track n={} len=[{min_len:.3},{max_len:.3}] first={first_raw:?}"
        , n);
    }
    QuatTrack { times, values }
}

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}

fn read_u16(bytes: &[u8], at: usize) -> Option<u16> {
    bytes.get(at..at + 2).map(|b| u16::from_le_bytes(b.try_into().unwrap()))
}

fn read_f32(bytes: &[u8], at: usize) -> Option<f32> {
    bytes.get(at..at + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()))
}

fn load_character_texture(
    client: &mut Client,
    m2: &wow_m2::M2Model,
    model_path: &str,
) -> Result<Option<Image>> {
    let base = model_path.trim_end_matches(".m2").trim_end_matches(".M2");
    let (dir, stem) = match base.rsplit_once('\\') {
        Some((d, f)) => (d.to_string(), f.to_string()),
        None => (String::new(), base.to_string()),
    };
    let mut candidates = Vec::new();
    for suffix in ["Skin00_00", "Skin00_01", "Skin00_02"] {
        candidates.push(format!("{dir}\\{stem}{suffix}.blp"));
    }
    for t in &m2.textures {
        let f = t.filename.string.to_string_lossy();
        if !f.is_empty() {
            candidates.push(f);
        }
    }
    for path in candidates {
        if !client.contains(&path) {
            continue;
        }
        return load_blp_image(client, &path);
    }
    println!("texture: none found for {model_path}");
    Ok(None)
}
