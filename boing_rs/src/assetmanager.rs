use macroquad::audio::{PlaySoundParams, Sound, load_sound, play_sound, play_sound_once};
use macroquad::prelude::*;
use std::{collections::HashMap, thread::AccessError};

#[derive(Default)]
pub struct AssetManager {
    textures: HashMap<String, Texture2D>,
    sounds: HashMap<String, Sound>,
}

impl AssetManager {
    pub async fn init() -> Self {
        let mut asset_manager = AssetManager {
            ..Default::default()
        };

        // Menu Textures
        asset_manager
            .load_texture("menu0", "images/menu0.png")
            .await;
        asset_manager
            .load_texture("menu1", "images/menu1.png")
            .await;

        // Table Texture
        asset_manager
            .load_texture("table", "images/table.png")
            .await;

        // GameOver Texture
        asset_manager.load_texture("over", "images/over.png").await;

        asset_manager.load_sound("down", "sounds/down.ogg").await;
        asset_manager.load_sound("up", "sounds/up.ogg").await;

        return asset_manager;
    }

    async fn load_texture(&mut self, key: &str, path: &str) {
        let texture = load_texture(path).await.unwrap();

        texture.set_filter(FilterMode::Nearest);
        self.textures.insert(key.to_string(), texture);
    }

    async fn load_sound(&mut self, key: &str, path: &str) {
        let sound = load_sound(path).await.unwrap();

        self.sounds.insert(key.to_string(), sound);
    }

    pub fn get_texture(&self, name: &str) -> &Texture2D {
        self.textures
            .get(name)
            .expect("All textures should be preloaded via init()")
    }

    pub fn get_sound(&self, path: &str) -> &Sound {
        self.sounds
            .get(path)
            .expect("All sound should be preloaded via init()")
    }
}
