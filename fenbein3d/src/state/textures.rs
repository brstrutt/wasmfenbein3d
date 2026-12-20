use std::{collections::HashMap, rc::Rc};

use crate::render::{
    colour::rgb_palette::RgbPalette,
    texel_provider::{TexelProvider, texture::Texture, tiling_texture::TilingTexture},
};

pub struct RawTexture {
    pub id: &'static str,
    pub bytes: &'static [u8],
}

#[macro_export]
macro_rules! include_texture {
    ($directory:literal, $name:literal, $extension:literal) => {
        RawTexture {
            id: $name,
            bytes: include_bytes!(concat!($directory, $name, $extension)),
        }
    };
}

pub struct TextureLibrary {
    textures: HashMap<String, Rc<Box<dyn TexelProvider>>>,
    palette: RgbPalette,
}

impl TextureLibrary {
    pub fn new() -> Self {
        TextureLibrary {
            textures: HashMap::new(),
            palette: RgbPalette::new(),
        }
    }

    pub async fn load(tiling_textures: &[&RawTexture], textures: &[&RawTexture]) -> Self {
        let mut library = TextureLibrary::new();
        for raw_texture in tiling_textures {
            library.insert_tiling_texture(&raw_texture).await;
        }
        for raw_texture in textures {
            library.insert_texture(&raw_texture).await;
        }
        library
    }

    pub async fn insert_tiling_texture(&mut self, raw_data: &RawTexture) {
        self.insert_tiling_texture_tracking_progress(raw_data, async |_| {})
            .await
    }
    pub async fn insert_tiling_texture_tracking_progress(
        &mut self,
        raw_data: &RawTexture,
        progress_callback: impl AsyncFn(usize),
    ) {
        self.textures.insert(
            String::from(raw_data.id),
            Rc::new(Box::new(
                TilingTexture::new_from_bytes_tracking_progress(
                    raw_data.bytes,
                    &mut self.palette,
                    progress_callback,
                )
                .await,
            )),
        );
    }

    pub async fn insert_texture(&mut self, raw_data: &RawTexture) {
        self.insert_texture_tracking_progress(raw_data, async |_| {})
            .await
    }
    pub async fn insert_texture_tracking_progress(
        &mut self,
        raw_data: &RawTexture,
        progress_callback: impl AsyncFn(usize),
    ) {
        self.textures.insert(
            String::from(raw_data.id),
            Rc::new(Box::new(
                Texture::new_from_bytes_tracking_progress(
                    raw_data.bytes,
                    &mut self.palette,
                    progress_callback,
                )
                .await,
            )),
        );
    }

    pub fn get(&self, id: &str) -> &Rc<Box<dyn TexelProvider>> {
        self.textures
            .get(id)
            .expect(format!("Failed to find texture with ID: {}", id).as_str())
    }
}
