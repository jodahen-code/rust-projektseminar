use assets::AssetManager;
use game::Game;
use gameobjects::Ball;
use macroquad::audio::{PlaySoundParams, play_sound, play_sound_once};
use macroquad::prelude::*;
use std::cmp::max;

mod assets;
mod config;
mod game;
mod gameobjects;
mod localstorage;

use config::PLAYER_SPEED;
use config::SCREEN_HEIGHT;
use config::SCREEN_WIDTH;

type ControlFn = fn() -> f32;

fn p1_controls() -> f32 {
    // Player 1 controls
    let mut player_move: f32 = 0.0;
    if is_key_down(KeyCode::W) {
        player_move = -PLAYER_SPEED;
    } else if is_key_down(KeyCode::S) {
        player_move = PLAYER_SPEED;
    }
    player_move
}

fn p2_controls() -> f32 {
    // Player 2 controls
    let mut player_move: f32 = 0.0;
    if is_key_down(KeyCode::Up) {
        player_move = -PLAYER_SPEED;
    } else if is_key_down(KeyCode::Down) {
        player_move = PLAYER_SPEED;
    }
    player_move
}

fn play_random_sound_once(name: &str, asset_manager: &AssetManager, count_random_sounds: u32) {
    let sound_variant = if count_random_sounds == 0 {
        0
    } else {
        rand::gen_range(0, count_random_sounds)
    };
    let full_sound_name = format!("{}{}", name, sound_variant);
    play_sound_once(asset_manager.get_sound(&full_sound_name));
}

#[macroquad::main("Boing")]
async fn main() {
    let asset_manager = AssetManager::init_with_loading_screen().await;

    rand::srand(miniquad::date::now() as u64);

    let mut num_players: i32 = 1;
    let mut game = Game::new();
    let mut game_state: GameState = GameState::MainMenu;

    play_sound(
        asset_manager.get_sound("theme"),
        PlaySoundParams {
            volume: 0.3,
            looped: true,
        },
    );

    // create virtual canvas
    let target: RenderTarget = render_target(800, 480);
    let mut camera: Camera2D = Camera2D::from_display_rect(Rect::new(0.0, 0.0, 800.0, 480.0));

    camera.render_target = Some(target.clone());

    pub enum GameState {
        MainMenu,
        Playing,
        GameOver,
    }

    info!("starte Loop");
    loop {
        // activate virtuelle canvas
        set_camera(&camera);
        clear_background(BLACK);

        game.draw(&asset_manager);

        match game_state {
            GameState::MainMenu => {
                if is_key_pressed(KeyCode::Space) {
                    game_state = GameState::Playing;
                    let mut controls = (Some(p1_controls as ControlFn), None);
                    controls.1 = if num_players == 2 {
                        Some(p2_controls as ControlFn)
                    } else {
                        None
                    };
                    game = Game::with_controls(controls);
                } else {
                    if num_players == 2 && is_key_pressed(KeyCode::Up) {
                        play_sound_once(asset_manager.get_sound("up"));
                        num_players = 1;
                    } else if num_players == 1 && is_key_pressed(KeyCode::Down) {
                        play_sound_once(asset_manager.get_sound("down"));
                        num_players = 2;
                    }
                }
                game.update(&asset_manager);

                let menu_image: String = format!("menu{}", num_players - 1);
                draw_texture(asset_manager.get_texture(&menu_image), 0.0, 0.0, WHITE);
            }
            GameState::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    // Reset to menu
                    game_state = GameState::MainMenu;
                    num_players = 1;

                    game = Game::new();
                }

                if max(game.bats[0].score, game.bats[1].score) > 9 {
                    game_state = GameState::GameOver
                } else {
                    game.update(&asset_manager);
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Space) {
                    // Reset to menu
                    game_state = GameState::MainMenu;
                    num_players = 1;

                    game = Game::new();
                }
                draw_texture(asset_manager.get_texture("over"), 0.0, 0.0, WHITE);
            }
        }

        draw_fps();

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

        next_frame().await
    }
}
