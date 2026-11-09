use crate::AssetManager;
use macroquad::{color::WHITE, texture::draw_texture};

pub struct Actor {
    pub x: f32,
    pub y: f32,
    pub sprite: String,
}

impl Actor {
    pub fn new(x: f32, y: f32, sprite: String) -> Self {
        Actor { x, y, sprite }
    }

    pub fn draw(&self, asset_manager: &AssetManager) {
        let texture = asset_manager.get_texture(&self.sprite);

        let top = self.y - texture.height() / 2.0;
        let left = self.x - texture.width() / 2.0;
        // info!("{}: x:{} y:{}", &self.sprite, self.x, self.y);
        draw_texture(texture, left, top, WHITE);
    }
}

