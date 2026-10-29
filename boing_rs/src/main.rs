use assetmanager::AssetManager;
use macroquad::audio::{PlaySoundParams, Sound, load_sound, play_sound, play_sound_once};
use macroquad::prelude::*;
use std::{collections::HashMap, thread::AccessError};

pub mod assetmanager;
pub mod localstorage;

const PLAYER_SPEED: f32 = 200.0;
const MAX_AI_SPEED: f32 = 200.0;
enum GameState {
    MainMenu,
    Playing,
    GameOver,
}

fn normalised(x: f32, y: f32) -> (f32, f32) {
    // Return a unit vector
    // Get length of vector (x,y) - math.hypot uses Pythagoras' theorem to get length of hypotenuse
    // of right-angle triangle with sides of length x and y
    // todo note on safety
    let length = x.hypot(y);
    (x / length, y / length)
}

fn sign(x: f32) -> i32 {
    // # Returns -1 or 1 depending on whether number is positive or negative
    if x < 0.0 { -1 } else { 1 }
}

struct Game {}

impl Game {
    fn new() -> Self {
        Game {}
    }

    fn draw(&self) {
        ()
    }
}

fn update(game: &mut Game) {
    ()
}

fn get_half_width() -> f32 {
    screen_width() / 2.0
}

fn get_half_height() -> f32 {
    screen_height() / 2.0
}

#[macroquad::main("Boing")]
async fn main() {
    // Globale variablen aus boing.py, für die wir hier noch eine Lösung brauchen
    // bzw. herausfinden müssen wo und wie wir sie brauchen.
    // num_players = 1
    // space_down = False
    let asset_manager = AssetManager::init().await;

    // let texture = load_texture("images/menu0.png");
    let mut num_players: i32 = 1;

    let mut game = Game::new();
    let mut game_state: GameState = GameState::MainMenu;

    loop {
        clear_background(BLACK);
        update(&mut game);
        game.draw();

        match game_state {
            GameState::MainMenu => {
                // in boing.py update()
                // if space_pressed:
                //     # Switch to play state, and create a new Game object, passing it the controls function for
                //     # player 1, and if we're in 2 player mode, the controls function for player 2 (otherwise the
                //     # 'None' value indicating this player should be computer-controlled)
                //     state = State.PLAY
                //     controls = [p1_controls]
                //     controls.append(p2_controls if num_players == 2 else None)
                //     game = Game(controls)
                // else:
                //     # Detect up/down keys
                //     if num_players == 2 and keyboard.up:
                //         game.play_sound("up", menu_sound=True)
                //         num_players = 1
                //     elif num_players == 1 and keyboard.down:
                //         game.play_sound("down", menu_sound=True)
                //         num_players = 2

                //     # Update the 'attract mode' game in the background (two AIs playing each other)
                //     game.update()
                if is_key_pressed(KeyCode::Escape) {
                    info!("Pressed Escape in MainMenu");
                }
                if is_key_pressed(KeyCode::Space) {
                    info!("Pressed Space in MainMenu. State now playing");
                    game_state = GameState::Playing;
                } else {
                    if num_players == 2 && is_key_pressed(KeyCode::Up) {
                        play_sound_once(asset_manager.get_sound("up"));
                        num_players = 1;
                    } else if num_players == 1 && is_key_pressed(KeyCode::Down) {
                        play_sound_once(asset_manager.get_sound("down"));
                        num_players = 2;
                    }
                }

                // render Menu here!
                // In boing.py draw():
                // menu_image = "menu" + str(num_players - 1)
                // screen.blit(menu_image, (0,0))
                let menu_image: String = format!("menu{}", num_players - 1);
                draw_texture(asset_manager.get_texture(&menu_image), 0.0, 0.0, WHITE);
            }
            GameState::Playing => {
                // let delta_time = get_frame_time();
                // if is_key_down(KeyCode::Right) {
                //     circle.x += MOVEMENT_SPEED * delta_time;
                //     direction_modifier += 0.05 * delta_time;
                // }
                // if is_key_down(KeyCode::Left) {
                //     circle.x -= MOVEMENT_SPEED * delta_time;
                //     direction_modifier -= 0.05 * delta_time;
                // }
                // if is_key_down(KeyCode::Down) {
                //     circle.y += MOVEMENT_SPEED * delta_time;
                // }
                // if is_key_down(KeyCode::Up) {
                //     circle.y -= MOVEMENT_SPEED * delta_time;
                // }
                // if is_key_down(KeyCode::Space) {
                //     if time_reloading >= reload_time {
                //         bullets.push(Shape {
                //             x: circle.x,
                //             y: circle.y,
                //             speed: circle.speed * 2.0,
                //             size: 5.0,
                //             collided: false,
                //         });

                //         time_reloading = 0.0;
                //     }

                //     time_reloading += delta_time;
                // }
                // if is_key_pressed(KeyCode::Escape) {
                //     game_state = GameState::Paused;
                // }

                // // Clamp X and Y to be within the screen
                // circle.x = clamp(circle.x, 0.0, screen_width());
                // circle.y = clamp(circle.y, 0.0, screen_height());

                // // Generate a new square
                // if rand::gen_range(0, 99) >= 95 {
                //     let size = rand::gen_range(16.0, 64.0);
                //     squares.push(Shape {
                //         size,
                //         speed: rand::gen_range(50.0, 150.0),
                //         x: rand::gen_range(size / 2.0, screen_width() - size / 2.0),
                //         y: -size,
                //         collided: false,
                //     });
                // }

                // // Movement
                // for square in &mut squares {
                //     square.y += square.speed * delta_time;
                // }
                // for bullet in &mut bullets {
                //     bullet.y -= bullet.speed * delta_time;
                // }

                // // Remove shapes outside of screen
                // squares.retain(|square| square.y < screen_height() + square.size);
                // bullets.retain(|bullet| bullet.y > 0.0 - bullet.size / 2.0);

                // // Remove collided shapes
                // squares.retain(|square| !square.collided);
                // bullets.retain(|bullet| !bullet.collided);

                // // Check for collisions
                // if squares.iter().any(|square| circle.collides_with(square)) {
                //     if score == high_score {
                //         // fs::write("highscore.dat", high_score.to_string()).ok();
                //         localstorage::set("highscore", &high_score.to_string());
                //     }
                //     game_state = GameState::GameOver;
                // }
                // for square in squares.iter_mut() {
                //     for bullet in bullets.iter_mut() {
                //         if bullet.collides_with(square) {
                //             bullet.collided = true;
                //             square.collided = true;
                //             score += square.size.round() as u32;
                //             high_score = high_score.max(score);
                //         }
                //     }
                // }

                // // Draw everything
                // for bullet in &bullets {
                //     draw_circle(bullet.x, bullet.y, bullet.size / 2.0, WHITE);
                // }
                // draw_circle(circle.x, circle.y, circle.size / 2.0, YELLOW);
                // for square in &squares {
                //     draw_rectangle(
                //         square.x - square.size / 2.0,
                //         square.y - square.size / 2.0,
                //         square.size,
                //         square.size,
                //         GREEN,
                //     );
                // }
                // draw_text(
                //     format!("Score: {}", score).as_str(),
                //     10.0,
                //     35.0,
                //     25.0,
                //     WHITE,
                // );
                // let highscore_text = format!("High score: {}", high_score);
                // let text_dimensions = measure_text(highscore_text.as_str(), None, 25, 1.0);
                // draw_text(
                //     highscore_text.as_str(),
                //     screen_width() - text_dimensions.width - 10.0,
                //     35.0,
                //     25.0,
                //     WHITE,
                // );
            }
            GameState::GameOver => {
                // if is_key_pressed(KeyCode::Space) {
                //     game_state = GameState::MainMenu;
                // }
                // let text = "GAME OVER!";
                // let text_dimensions = measure_text(text, None, 50, 1.0);
                // draw_text(
                //     text,
                //     screen_width() / 2.0 - text_dimensions.width / 2.0,
                //     screen_height() / 2.0,
                //     50.0,
                //     RED,
                // );
            }
        }

        next_frame().await
    }
}
