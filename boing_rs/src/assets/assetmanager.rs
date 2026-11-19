use macroquad::audio::{Sound, load_sound};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::Path;

use crate::assets::soundfiles;
use crate::assets::texturefiles;

#[derive(Default)]
pub struct AssetManager {
    textures: HashMap<String, Texture2D>,
    sounds: HashMap<String, Sound>,
}

impl AssetManager {
    pub async fn init_with_loading_screen() -> AssetManager {
        let asset_manager_loading_routine = start_coroutine(AssetManager::init());

        // Show loading screen
        while !asset_manager_loading_routine.is_done() {
            clear_background(BLACK);

            let text = format!(
                "Loading resources {}",
                ".".repeat(((get_time() * 2.) as usize) % 4)
            );
            draw_text(
                &text,
                screen_width() / 2. - 160.,
                screen_height() / 2.,
                40.,
                WHITE,
            );

            let sebi = r#"const LEGENDE Sebastian =  {Cooler Typ!}"#.to_string();
            draw_text(&sebi, screen_width() / 2., screen_height() - 90., 20., PINK);

            next_frame().await;
        }

        asset_manager_loading_routine.retrieve().unwrap()
    }

    pub async fn init() -> Self {
        let mut asset_manager = AssetManager {
            ..Default::default()
        };
        let start = get_time();

        // load all textures using mod texturefiles
        for texture_path in texturefiles::TEXTUREFILES {
            let path = texture_path;
            let name = Path::new(path).file_stem().unwrap().to_str().unwrap();

            asset_manager.load_texture(name, path).await;
        }
        let elapsed = get_time() - start;
        debug!("Time to load all images: {}s", elapsed);

        let start = get_time();
        // load all sounds using mod soundfiles
        for sound_path in soundfiles::SOUNDFILES {
            let path = sound_path;
            let name = Path::new(path).file_stem().unwrap().to_str().unwrap();

            asset_manager.load_sound(name, path).await;
        }

        let elapsed = get_time() - start;
        debug!("Time to load all sounds {}s", elapsed);

        asset_manager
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
