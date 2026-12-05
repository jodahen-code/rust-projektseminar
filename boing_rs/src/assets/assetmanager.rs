use macroquad::audio::{Sound, load_sound};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::Path;

use crate::assets::soundfiles;
use crate::assets::texturefiles;
use crate::config::{SCREEN_HEIGHT, SCREEN_WIDTH};

#[derive(Default)]
pub struct AssetManager {
    textures: HashMap<String, Texture2D>,
    sounds: HashMap<String, Sound>,
}

impl AssetManager {
    pub async fn init_with_loading_screen() -> AssetManager {
        let asset_manager_loading_routine = start_coroutine(AssetManager::init());

        // create virtual canvas
        let target: RenderTarget = render_target(800, 480);
        let mut camera: Camera2D = Camera2D::from_display_rect(Rect::new(0.0, 0.0, 800.0, 480.0));
        camera.render_target = Some(target.clone());

        // Show loading screen
        while !asset_manager_loading_routine.is_done() {
            set_camera(&camera);
            clear_background(BLACK);

            let text = format!(
                "Loading resources {}",
                ".".repeat(((get_time() * 2.) as usize) % 4)
            );
            draw_text(
                &text,
                SCREEN_WIDTH / 2. - 160.,
                SCREEN_HEIGHT / 2.,
                40.,
                WHITE,
            );

            // back to real canvas
            set_default_camera();

            // dynamic scale for display
            let scale: f32 = f32::min(
                screen_width() / SCREEN_WIDTH,
                screen_height() / SCREEN_HEIGHT,
            );

            let width: f32 = SCREEN_WIDTH * scale;
            let height: f32 = SCREEN_HEIGHT * scale;

            let offset_x: f32 = (screen_width() - width) / 2.0;
            let offset_y: f32 = (screen_height() - height) / 2.0;

            // draw scaled canvas
            clear_background(BLACK);
            draw_texture_ex(
                &target.texture,
                offset_x,
                offset_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(width, height)),
                    flip_y: true,
                    ..Default::default()
                },
            );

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
