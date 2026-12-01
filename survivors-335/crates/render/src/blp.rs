//! Minimal BLP decode into a Bevy image, shared by model and terrain modes.

use anyhow::{Context, Result};
use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use mortal_assets_335::Client;

pub fn load_blp_image(client: &mut Client, path: &str) -> Result<Option<Image>> {
    if !client.contains(path) {
        return Ok(None);
    }
    let bytes = client.read(path).with_context(|| path.to_string())?;
    let blp = wow_blp::parser::load_blp_from_buf(&bytes).with_context(|| path.to_string())?;
    let image = wow_blp::convert::blp_to_image(&blp, 0).with_context(|| path.to_string())?;
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    println!("texture: {path} ({width}x{height})");
    Ok(Some(Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba.into_raw(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )))
}
