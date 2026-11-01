use assetmanager::AssetManager;
use macroquad::audio::{PlaySoundParams, Sound, load_sound, play_sound, play_sound_once};
use macroquad::input::KeyCode::N;
use macroquad::prelude::*;
use std::sync::Mutex;
use std::{cmp::max, cmp::min, collections::HashMap};

use crate::localstorage::get;

pub mod assetmanager;
pub mod localstorage;

const PLAYER_SPEED: f32 = 6.0;
const MAX_AI_SPEED: f32 = 6.0;

static mut BALL_SPEED: u32 = 0;

enum GameState {
    MainMenu,
    Playing,
    GameOver,
}

type ControlFn = fn() -> f32;

fn normalised(x: f32, y: f32) -> (f32, f32) {
    // Return a unit vector
    // Get length of vector (x,y) - math.hypot uses Pythagoras' theorem to get length of hypotenuse
    // of right-angle triangle with sides of length x and y
    // todo note on safety
    let length = x.hypot(y);
    (x / length, y / length)
}

fn get_half_width() -> f32 {
    screen_width() / 2.0
}

fn get_half_height() -> f32 {
    screen_height() / 2.0
}

fn p1_controls() -> f32 {
    // Player 1 controls
    let mut player_move: f32 = 0.0;
    if is_key_pressed(KeyCode::W) {
        player_move = -PLAYER_SPEED;
    } else if is_key_pressed(KeyCode::S) {
        player_move = PLAYER_SPEED;
    }
    player_move
}

fn p2_controls() -> f32 {
    // Player 2 controls
    let mut player_move: f32 = 0.0;
    if is_key_pressed(KeyCode::Up) {
        player_move = -PLAYER_SPEED;
    } else if is_key_pressed(KeyCode::Down) {
        player_move = PLAYER_SPEED;
    }
    player_move
}

struct Ball {
    actor: Actor,
    dx: f32,
    dy: f32,
    speed: i32,
}

impl Ball {
    fn new(dx: f32) -> Self {
        Ball {
            actor: Actor::new(get_half_width(), get_half_height(), "blank".to_string()),
            dx,
            dy: 0.0,
            speed: 5,
        }
    }

    fn update(&mut self, bats: &mut [Bat; 2], impacts: &mut Vec<Impact>, ai_offset: &mut i32) {
        let original_x: f32 = self.actor.x;

        self.actor.x += self.dx;
        self.actor.y += self.dy;

        // check to see if ball needs to bounce off a bat
        if ((self.actor.x - get_half_width()).abs() >= 344.0)
            && ((original_x - get_half_width()).abs() < 344.0)
        {
            let new_dir_x: f32;
            let bat: &mut Bat;
            let difference_y: f32;

            if self.actor.x < get_half_width() {
                new_dir_x = 1.0;
                bat = &mut bats[0];
            } else {
                new_dir_x = -1.0;
                bat = &mut bats[1];
            }

            difference_y = self.actor.y - bat.actor.y;

            // check if Ball has collision  with bat
            if difference_y > -64.0 && difference_y < 64.0 {
                // Bounce the opposite way on the X axis
                self.dx = -self.dx;

                // Deflect slightly up or down depending on where ball hit bat
                self.dy += difference_y / 128.0;

                // Limiting bouncing on Y axis
                self.dy = self.dy.max(-1.0).min(1.0);

                let dxy: (f32, f32) = normalised(self.dx, self.dy);
                self.dx = dxy.0;
                self.dy = dxy.1;

                impacts.push(Impact::new(self.actor.x - new_dir_x * 10.0, self.actor.y));

                // Increase Speed
                self.speed += 1;

                *ai_offset = rand::gen_range(-10, 10);

                bat.timer = 10;

                // TODO: Sound play for impact
                // game.play_sound("hit", 5)  # play every time in addition to:
                // if self.speed <= 10:
                //     game.play_sound("hit_slow", 1)
                // elif self.speed <= 12:
                //     game.play_sound("hit_medium", 1)
                // elif self.speed <= 16:
                //     game.play_sound("hit_fast", 1)
                // else:
                //     game.play_sound("hit_veryfast", 1)
            }

            // collision with top or bottom of the arena
            if (self.actor.y - get_half_height()).abs() > 220.0 {
                self.dy = -self.dy;
                self.actor.y += self.dy;

                impacts.push(Impact::new(self.actor.x, self.actor.y))

                // TODO: Sound play bounce
                // # Sound effect
                // game.play_sound("bounce", 5)
                // game.play_sound("bounce_synth", 1)
            }
        }
    }

    fn out(&self) -> bool {
        self.actor.x < 0.0 || self.actor.x > screen_width()
    }
}

struct Impact {
    actor: Actor,
    time: u8,
}

impl Impact {
    fn new(x: f32, y: f32) -> Self {
        Impact {
            actor: Actor::new(x, y, "blank".to_string()),
            time: 0,
        }
    }

    fn update(&mut self) {
        self.actor.sprite = format!("impact{}", (self.time / 2))
    }
}

struct Actor {
    x: f32,
    y: f32,
    sprite: String,
}

impl Actor {
    fn new(x: f32, y: f32, sprite: String) -> Self {
        Actor { x, y, sprite }
    }

    fn draw(&self, asset_manager: &AssetManager) {
        draw_texture(asset_manager.get_texture(&self.sprite), self.x, self.y, WHITE);
    }
}

struct Bat {
    player: i32,
    move_function: Option<ControlFn>,
    score: i32,
    timer: i32,
    actor: Actor,
}

impl Bat {
    fn new(player: i32, move_function: Option<ControlFn>) -> Self {
        let x: f32 = if player == 0 { 40.0 } else { 760.0 };
        let y: f32 = 240.0;

        info!("player {} at x : {}", player, x);
        let bat = Bat {
            player,
            move_function: move_function,
            score: 0,
            timer: 0,
            actor: Actor::new(x, y, "blank".to_string()),
        };

        bat
    }

    fn update(&mut self, ball: &Ball) {
        self.timer -= 1;

        let y_movement: f32;
        if let Some(f) = self.move_function {
            y_movement = f();
        } else {
            y_movement = Self::ai(&ball);
        }

        self.actor.x = clamp(self.actor.x + y_movement, 80.0, 400.0);

        let mut frame = 0;
        if self.timer > 0 {
            if ball.out() {
                frame = 2;
            } else {
                frame = 1;
            }
        }
        self.actor.sprite = format!("bat{}{}", self.player.to_string(), frame);
    }

    fn ai(ball: &Ball) -> f32 {
        //TODO
        let test: f32 = 0.0;
        test
    }
}

struct Game {
    bats: [Bat; 2],
    ball: Ball,
    impacts: Vec<Impact>,
    ai_offset: i32,
}

impl Game {
    fn new() -> Self {
        Game {
            bats: [Bat::new(0, None), Bat::new(1, None)],
            ai_offset: 0,
            ball: Ball::new(-1.0),
            impacts: Vec::new(),
        }
    }

    fn with_controls(controls: (Option<ControlFn>, Option<ControlFn>)) -> Self {
        Game {
            bats: [Bat::new(0, controls.0), Bat::new(1, controls.1)],
            ai_offset: 0,
            ball: Ball::new(-1.0),
            impacts: Vec::new(),
        }
    }

    fn draw(&self, asset_manager: &AssetManager) {
        //   # Draw background
        // screen.blit("table", (0,0))
        draw_texture(asset_manager.get_texture("table"), 0.0, 0.0, WHITE);

        // # Draw 'just scored' effects, if required
        // for p in (0,1):
        //     if self.bats[p].timer > 0 and game.ball.out():
        //         screen.blit("effect" + str(p), (0,0))
        for (p, bat) in self.bats.iter().enumerate() {
            if bat.timer > 0 && self.ball.out() {
                draw_texture(
                    asset_manager.get_texture(&format!("effect{}", p)),
                    0.0,
                    0.0,
                    WHITE,
                );
            }
        }

        // # Draw bats, ball and impact effects - in that order. Square brackets are needed around the ball because
        // # it's just an object, whereas the other two are lists - and you can't directly join an object onto a
        // # list without first putting it in a list
        // for obj in self.bats + [self.ball] + self.impacts:
        //     obj.draw()
        for bat in &self.bats {
            bat.actor.draw(asset_manager);
        }

        self.ball.actor.draw(asset_manager);

        for impact in &self.impacts {
            impact.actor.draw(asset_manager);
        }

        // # Display scores - outer loop goes through each player
        for (p, _) in self.bats.iter().enumerate() {
            // Convert score into a string of 2 digits (e.g. "05") so we can later get the individual digits

            let score = format!("{:02}", self.bats[p].score);
            //     # Inner loop goes through each digit
            for i in 0..=1 {
                // Digit sprites are numbered 00 to 29, where the first digit is the color (0 = gray,
                // 1 = blue, 2 = green) and the second digit is the digit itself
                // Color is usually gray but turns red or green (depending on player number) when a
                // point has just been scored

                let mut color = "0";
                let other_p = 1 - p;
                if self.bats[other_p].timer > 0 && self.ball.out() {
                    color = if p == 0 { "2" } else { "1" };
                }
                let image = format!(
                    "digit{}{}",
                    color,
                    score.chars().nth(i).expect("Score should be 2 chars long")
                );
                draw_texture(asset_manager.get_texture(&image), (255 + (160 * p) + (i * 55)) as f32, 46.0, WHITE);

            }
        }
    }

    fn update(&mut self) {
        // Update all active objects
        // for obj in self.bats + [self.ball] + self.impacts:
        //     obj.update()
        self.bats[0].update(&self.ball);
        self.bats[1].update(&self.ball);
        self.ball
            .update(&mut self.bats, &mut self.impacts, &mut self.ai_offset);
        self.impacts.iter_mut().for_each(|impact| impact.update());

        // # Remove any expired impact effects from the list. We go through the list backwards, starting from the last
        // # element, and delete any elements those time attribute has reached 10. We go backwards through the list
        // # instead of forwards to avoid a number of issues which occur in that scenario. In the next chapter we will
        // # look at an alternative technique for removing items from a list, using list comprehensions.
        // for i in range(len(self.impacts) - 1, -1, -1):
        //     if self.impacts[i].time >= 10:
        //         del self.impacts[i]
        self.impacts.retain(|impact| impact.time < 10);

        // # Has ball gone off the left or right edge of the screen?
        // if self.ball.out():
        //     # Work out which player gained a point, based on whether the ball
        //     # was on the left or right-hand side of the screen
        //     scoring_player = 1 if self.ball.x < HALF_WIDTH else 0
        //     losing_player = 1 - scoring_player

        if self.ball.out() {
            let scoring_player = if self.ball.actor.x < get_half_width() {
                1
            } else {
                0
            };
            let losing_player = 1 - scoring_player;

            //     # We use the timer of the player who has just conceded a point to decide when to create a new ball in the
            //     # centre of the level. This timer starts at zero at the beginning of the game and counts down by one every
            //     # frame. Therefore, on the frame where the ball first goes off the screen, the timer will be less than zero.
            //     # We set it to 20, which means that this player's bat will display a different animation frame for 20
            //     # frames, and a new ball will be created after 20 frames
            //     if self.bats[losing_player].timer < 0:
            //         self.bats[scoring_player].score += 1
            if self.bats[losing_player].timer < 0 {
                self.bats[scoring_player].score += 1;

                //   TODO:      game.play_sound("score_goal", 1)

                //         self.bats[losing_player].timer = 20
                self.bats[losing_player].timer = 20;
            }
            //     elif self.bats[losing_player].timer == 0:
            else if self.bats[losing_player].timer == 0 {
                //         # After 20 frames, create a new ball, heading in the direction of the player who just missed the ball
                //     direction = -1 if losing_player == 0 else 1
                //  self.ball = Ball(direction)
                let direction = if losing_player == 0 { -1.0 } else { 1.0 };
                self.ball = Ball::new(direction);
            }
        }
    }
}

#[macroquad::main("Boing")]
async fn main() {
    // Globale variablen aus boing.py, für die wir hier noch eine Lösung brauchen
    // bzw. herausfinden müssen wo und wie wir sie brauchen.
    // num_players = 1
    // space_down = False
    info!("lade Assets");
    let asset_manager = AssetManager::init().await;

    rand::srand(miniquad::date::now() as u64);

    // let texture = load_texture("images/menu0.png");
    let mut num_players: i32 = 1;

    let mut game = Game::new();
    let mut game_state: GameState = GameState::MainMenu;
    info!("starte Loop");
    loop {
        info!("halfheight {} half width {}", get_half_height(), get_half_width() );

        
        clear_background(BLACK);
        game.draw(&asset_manager);

        match game_state {
            GameState::MainMenu => {
                if is_key_pressed(KeyCode::Space) {
                    info!("Pressed Space in MainMenu. State now playing");
                    game_state = GameState::Playing;
                    let mut controls = (Some(p1_controls as ControlFn), None);
                    controls.1 = if num_players == 2 {
                        Some(p2_controls as ControlFn)
                    } else {
                        None
                    };
                    Game::with_controls(controls);
                } else {
                    if num_players == 2 && is_key_pressed(KeyCode::Up) {
                        play_sound_once(asset_manager.get_sound("up"));
                        num_players = 1;
                    } else if num_players == 1 && is_key_pressed(KeyCode::Down) {
                        play_sound_once(asset_manager.get_sound("down"));
                        num_players = 2;
                    }
                }
                game.update();

                let menu_image: String = format!("menu{}", num_players - 1);
                draw_texture(asset_manager.get_texture(&menu_image), 0.0, 0.0, WHITE);
            }
            GameState::Playing => {
                // from boing.py
                // Has anyone won?
                // if max(game.bats[0].score, game.bats[1].score) > 9:
                //     state = State.GAME_OVER
                // else:
                //     game.update()
                if is_key_pressed(KeyCode::Escape) {
                    // Reset to menu
                    game_state = GameState::MainMenu;
                    num_players = 1;

                    game = Game::new();
                }

                if max(game.bats[0].score, game.bats[1].score) > 9 {
                    game_state = GameState::GameOver
                } else {
                    game.update();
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
        
        draw_text("HALLO", 0.0, 0.0, 10.0, WHITE);
        next_frame().await
    }
}
