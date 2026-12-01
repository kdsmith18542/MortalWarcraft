//! Terrain spike: render one 3.3.5a ADT tile from its MCVT/MCNR/MCLY data.
//! One mesh per MCNK chunk, base texture layer only for now.

use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;

use anyhow::{bail, Context, Result};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use mortal_assets_335::Client;
use wow_adt::{parse_adt, ParsedAdt};

use crate::blp::load_blp_image;

const CHUNK_YARDS: f32 = 533.333_3 / 16.0;
const STEP: f32 = CHUNK_YARDS / 8.0;

#[derive(Resource)]
struct TerrainScene {
    chunks: Vec<(Mesh, u32)>,
    images: Vec<(u32, Image)>,
    center: Vec3,
}

pub fn run(client: &mut Client, adt_path: &str) -> Result<()> {
    let bytes = client
        .read(adt_path)
        .with_context(|| adt_path.to_string())?;
    let root = match parse_adt(&mut Cursor::new(bytes))? {
        ParsedAdt::Root(root) => root,
        other => bail!("not a root ADT: {:?}", other.file_type()),
    };
    println!(
        "terrain {adt_path}: {} chunks, {} textures",
        root.terrain_chunk_count(),
        root.texture_count()
    );

    let mut images: BTreeMap<u32, Image> = BTreeMap::new();
    let mut chunks = Vec::new();
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);

    for chunk in &root.mcnk_chunks {
        let Some(heights) = chunk.heights.as_ref() else {
            continue;
        };
        let Some(layers) = chunk.layers.as_ref() else {
            continue;
        };
        let Some(layer) = layers.layers.first() else {
            continue;
        };
        let tex_id = layer.texture_id;
        if !images.contains_key(&tex_id) {
            let tex_path = root
                .textures
                .get(tex_id as usize)
                .cloned()
                .unwrap_or_default();
            if let Some(image) = load_blp_image(client, &tex_path)? {
                images.insert(tex_id, image);
            }
        }

        // Raw MCNK position is [X, Y, Z] with Z up; the crate's
        // world_position() helper reorders it to [Z, X, Y], which is wrong
        // for 3.3.5a files.
        let world = chunk.header.position;
        let mut vertices = Vec::with_capacity(145);
        let mut uvs = Vec::with_capacity(145);
        let mut push = |col: f32, row: f32, height: f32| {
            let x = world[0] + col * STEP;
            let y = world[1] + row * STEP;
            let z = world[2] + height;
            let v = Vec3::new(-y, z, -x);
            vertices.push(v);
            uvs.push([col / 8.0, row / 8.0]);
            min = min.min(v);
            max = max.max(v);
        };
        for row in 0..9 {
            for col in 0..9 {
                let h = heights.heights.get(row * 17 + col).copied().unwrap_or(0.0);
                push(col as f32, row as f32, h);
            }
            if row < 8 {
                for col in 0..8 {
                    let h = heights.heights.get(row * 17 + 9 + col).copied().unwrap_or(0.0);
                    push(col as f32 + 0.5, row as f32 + 0.5, h);
                }
            }
        }

        let outer = |row: usize, col: usize| (row * 17 + col) as u32;
        let inner = |row: usize, col: usize| (row * 17 + 9 + col) as u32;
        let mut indices = Vec::with_capacity(8 * 8 * 12);
        for row in 0..8 {
            for col in 0..8 {
                let tl = outer(row, col);
                let tr = outer(row, col + 1);
                let bl = outer(row + 1, col);
                let br = outer(row + 1, col + 1);
                let center = inner(row, col);
                indices.extend_from_slice(&[tl, tr, center]);
                indices.extend_from_slice(&[tr, br, center]);
                indices.extend_from_slice(&[br, bl, center]);
                indices.extend_from_slice(&[bl, tl, center]);
            }
        }

        let mut normals = vec![Vec3::ZERO; vertices.len()];
        for tri in indices.chunks(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let n = (vertices[b] - vertices[a]).cross(vertices[c] - vertices[a]);
            normals[a] += n;
            normals[b] += n;
            normals[c] += n;
        }
        for n in &mut normals {
            *n = n.normalize_or_zero();
        }

        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vertices.iter().map(|v| v.to_array()).collect::<Vec<_>>(),
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            normals.iter().map(|n| n.to_array()).collect::<Vec<_>>(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_indices(Indices::U32(indices));
        chunks.push((mesh, tex_id));
    }

    println!(
        "terrain meshes: {} chunks, {} textures",
        chunks.len(),
        images.len()
    );
    let center = (min + max) * 0.5;

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Mortal Survivors 3.3.5a — {adt_path}"),
                resolution: bevy::window::WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.48, 0.62, 0.82)))
        .insert_resource(GlobalAmbientLight {
            color: Color::WHITE,
            brightness: 500.0,
            ..default()
        })
        .insert_resource(TerrainScene {
            chunks,
            images: images.into_iter().collect(),
            center,
        })
        .add_systems(Startup, setup)
        .run();
    Ok(())
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    scene: Res<TerrainScene>,
) {
    let c = scene.center;
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(c.x + 60.0, c.y + 90.0, c.z + 120.0).looking_at(c, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(c.x - 100.0, c.y + 200.0, c.z + 100.0)
            .looking_at(c, Vec3::Y),
    ));
    let mut texture_handles = HashMap::<u32, Handle<Image>>::new();
    for (id, image) in scene.images.iter() {
        texture_handles.insert(*id, images.add(image.clone()));
    }
    let mut material_handles = HashMap::<u32, Handle<StandardMaterial>>::new();
    for (id, _) in scene.images.iter() {
        let texture = texture_handles.get(id).cloned();
        material_handles.insert(
            *id,
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: texture,
                perceptual_roughness: 0.9,
                cull_mode: Some(Face::Back),
                ..default()
            }),
        );
    }
    let fallback = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.42, 0.28),
        perceptual_roughness: 0.9,
        cull_mode: Some(Face::Back),
        ..default()
    });

    for (mesh, tex_id) in &scene.chunks {
        let material = material_handles.get(tex_id).cloned().unwrap_or(fallback.clone());
        commands.spawn((Mesh3d(meshes.add(mesh.clone())), MeshMaterial3d(material)));
    }
    println!("terrain rendering at {:?}", c);
}
