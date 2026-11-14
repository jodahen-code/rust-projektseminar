use assetmanager::AssetManager;
use macroquad::audio::{PlaySoundParams, play_sound, play_sound_once};
use macroquad::input::KeyCode::S;
use macroquad::miniquad::Comparison::Greater;
use macroquad::prelude::*;
use std::cmp::max;

pub mod assetmanager;
pub mod localstorage;

const PLAYER_SPEED: f32 = 300.0;
const MAX_AI_SPEED: f32 = 300.0;

const SCREEN_HEIGHT: f32 = 480.0;
const SCREEN_WIDTH: f32 = 800.0;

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

struct Ball {
    actor: Actor,
    dx: f32,
    dy: f32,
    speed: f32,
}

impl Ball {
    fn new(dx: f32) -> Self {
        // Ball {
        //     actor: Actor::new(get_half_width(), get_half_height(), "ball".to_string()),
        //     dx: 0.0,
        //     dy: -1.,
        //     speed: 300.0, // is in pixels per second
        // }
        Ball {
            actor: Actor::new(get_half_width(), get_half_height(), "ball".to_string()),
            dx,
            dy: 0.0,
            speed: 700.0, // is in pixels per second
        }
    }

    fn update(
        &mut self,
        bats: &mut [Bat; 2],
        impacts: &mut Vec<Impact>,
        ai_offset: &mut f32,
        asset_manager: &AssetManager,
    ) {
        // TODO: calculate next distance of ball based on
        // get_frametime(time since last frame) and its current speed (pixel/second)
        // then math floor or ceil and get the pixels we want to  travel. Then iterate through.

        // TESTING:
        // ball collision direction
        // We need to make sure, that the ball does not skip any pixels in this update method where
        // a collision should have happened.
        // Well first analyse the bug currently happening, by checking, when the ball is outside of
        // any possible space. For example if it is outside its allowed y range

        // for _i in 0..self.speed {
        // Store previous x position

        let delta_time: f32 = get_frame_time();
        let center_x: f32 = SCREEN_WIDTH/2.0;
        let center_y: f32 = SCREEN_HEIGHT/2.0;

        // Start Position in Frame
        let original_x: f32 = self.actor.x;
        let original_y: f32 = self.actor.y;

        // movement of ball in frame
        let dx: f32 = delta_time * self.dx * self.speed;
        let dy: f32 = delta_time * self.dy * self.speed;

        // movement ball based on dx and dy
        self.actor.x += dx;
        self.actor.y += dy;

        // New Position in next Frame
        let new_x: f32 = self.actor.x;
        let new_y: f32 = self.actor.y;
        
        // which bat plane (left or right side)
        let (collision_x, bat) = if new_x < center_x {
            (center_x - 344.0, &mut bats[0])
        }
        else {
            (center_x + 344.0, &mut bats[1])
        };

        // check if ball crossed bat plane
        let crossed_bat = if new_x < original_x {
            original_x > collision_x && new_x <= collision_x
        }
        else {
            original_x < collision_x && new_x >= collision_x
        };

        // if ball has crossed bat position
        if crossed_bat {
            // time of collision within the frame
            let t: f32 = (collision_x - original_x) / dx;

            // y_position of ball while crossing bat plane
            let collision_y: f32 = original_y + (dy) * t;

            let difference_y: f32 = collision_y - bat.actor.y;

            // check if Ball collides with bat
            if difference_y.abs() <= 64.0 {

                self.actor.x = if new_x < original_x {
                    collision_x + 1.0
                }
                else {
                    collision_x + -1.0
                };

                // bounce off bat
                self.dx = -self.dx;

                // Deflect slightly up or down depending on where ball hit bat
                self.dy += difference_y / 128.0;

                // Limiting bouncing on Y axis
                self.dy = clamp(self.dy, -1.0, 1.0);

                let dxy: (f32, f32) = normalised(self.dx, self.dy);
                self.dx = dxy.0;
                self.dy = dxy.1;

                impacts.push(Impact::new(self.actor.x, self.actor.y));

                // Increase Speed
                self.speed = clamp(self.speed + 20.0, 200.0, 1000.0);
                // info!("speed: {}", self.speed);

                *ai_offset = rand::gen_range(-10.0, 11.0);

                bat.timer = 20;

                // Sound play for impact
                // game.play_sound("hit", 5)  # play every time in addition to:
                // if self.speed <= 10:
                //     game.play_sound("hit_slow", 1)
                // elif self.speed <= 12:
                //     game.play_sound("hit_medium", 1)
                // elif self.speed <= 16:
                //     game.play_sound("hit_fast", 1)
                // else:
                //     game.play_sound("hit_veryfast", 1)

                play_random_sound_once("hit", asset_manager, 5);
                if self.speed < 800. {
                    play_random_sound_once("hit_slow", asset_manager, 1);
                } else if self.speed <= 830. {
                    play_random_sound_once("hit_medium", asset_manager, 1);
                } else if self.speed <= 880. {
                    play_random_sound_once("hit_fast", asset_manager, 1);
                } else {
                    play_random_sound_once("hit_veryfast", asset_manager, 1);
                }
            }
        }


        draw_line(0.0, get_half_height() - 220. , screen_width(), get_half_height() - 220.0 , 3.0, RED);
        draw_line(0.0, get_half_height() + 220. , screen_width(), get_half_height() + 220.0 , 3.0, RED);


        // check collision with top or bottom of the arena
        if (self.actor.y - center_y).abs() >= 220.0 {

            // y-position of collision
            let collision_y: f32 = if (self.actor.y - center_y) > 0.0 {SCREEN_HEIGHT - 20.0} else { 20.0 };

            let t: f32 = (collision_y - original_y) / dy;

            // is the collision with top or bottom
            let collision_x: f32 = original_x + t * dx;

            self.actor.x = collision_x;
            self.actor.y = collision_y;

            // bounce off wall
            self.dy = -self.dy;
            // self.actor.y += self.dy; 

            impacts.push(Impact::new(self.actor.x, self.actor.y));

            // self.speed = clamp(self.speed + 20.0, 0.0, 1000.0);
            // self.speed += 20.;
            // TESTING:
            info!("new speed {}\nmy pos is at y: {}", self.speed, self.actor.y);
            
            // # Sound effect
            // game.play_sound("bounce", 5)
            // game.play_sound("bounce_synth", 1)
            play_random_sound_once("bounce", asset_manager, 5);
            play_random_sound_once("bounce_synth", asset_manager, 1);
        }

        // TESTING:
        if self.actor.y < get_half_height() - 220. || self.actor.y >  get_half_height() + 220.{
            warn!(
                "ball left topside with y:{}  \nI moved {} pixels in y\n and my previous y was {}\n my end speed was {}",
                self.actor.y,
                get_frame_time() * self.dy * self.speed,
                original_y,
                self.speed
            );
            panic!();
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
        self.actor.sprite = format!("impact{}", (self.time / 2));

        self.time += 1;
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
        let texture = asset_manager.get_texture(&self.sprite);

        let top = self.y - texture.height() / 2.0;
        let left = self.x - texture.width() / 2.0;
        // info!("{}: x:{} y:{}", &self.sprite, self.x, self.y);
        draw_texture(texture, left, top, WHITE);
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

        Bat {
            player,
            move_function,
            score: 0,
            timer: 0,
            actor: Actor::new(x, y, "blank".to_string()),
        }
    }

    fn update(&mut self, ball: &Ball, ai_offset: &f32) {
        self.timer -= 1;

        let y_movement: f32;
        if let Some(f) = self.move_function {
            y_movement = get_frame_time() * f();
        } else {
            y_movement = get_frame_time() * Self::ai(self, ball, ai_offset);
        }

        self.actor.y = clamp(self.actor.y + y_movement, 80.0, 400.0);

        let mut frame = 0;
        if self.timer > 0 {
            if ball.out() {
                frame = 2;
            } else {
                frame = 1;
            }
        }
        self.actor.sprite = format!("bat{}{}", self.player, frame);
    }

    fn ai(&self, ball: &Ball, ai_offset: &f32) -> f32 {
        // Ai logic (from python script)
        // debug!("AI movement");
        let x_distance: f32 = (ball.actor.x - self.actor.x).abs();

        let target_y_1: f32 = get_half_height();

        let target_y_2: f32 = ball.actor.y + ai_offset;

        let weight1: f32 = (x_distance / get_half_width()).min(1.0);
        let weight2: f32 = 1.0 - weight1;

        let target_y: f32 = (weight1 * target_y_1) + (weight2 * target_y_2);

        let ai_speed: f32 = clamp(
            (target_y - self.actor.y) * 60.0,
            -MAX_AI_SPEED,
            MAX_AI_SPEED,
        );

        ai_speed
    }
}

struct Game {
    bats: [Bat; 2],
    ball: Ball,
    impacts: Vec<Impact>,
    ai_offset: f32,
}

impl Game {
    fn new() -> Self {
        Game {
            bats: [Bat::new(0, None), Bat::new(1, None)],
            ai_offset: 0.0,
            ball: Ball::new(-1.0),
            impacts: Vec::new(),
        }
    }

    fn with_controls(controls: (Option<ControlFn>, Option<ControlFn>)) -> Self {
        Game {
            bats: [Bat::new(0, controls.0), Bat::new(1, controls.1)],
            ai_offset: 0.0,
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
                draw_texture(
                    asset_manager.get_texture(&image),
                    (255 + (160 * p) + (i * 55)) as f32,
                    46.0,
                    WHITE,
                );
            }
        }
    }

    fn update(&mut self, asset_manager: &AssetManager) {
        // Update all active objects
        // for obj in self.bats + [self.ball] + self.impacts:
        //     obj.update()
        self.bats[0].update(&self.ball, &self.ai_offset);
        self.bats[1].update(&self.ball, &self.ai_offset);
        self.ball.update(
            &mut self.bats,
            &mut self.impacts,
            &mut self.ai_offset,
            asset_manager,
        );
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

                // game.play_sound("score_goal", 1)
                play_random_sound_once("score_goal", asset_manager, 1);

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
    info!("lade Assets");
    let asset_manager = AssetManager::init().await;

    rand::srand(miniquad::date::now() as u64);

    // let texture = load_texture("images/menu0.png");
    let mut num_players: i32 = 1;

    let mut game = Game::new();
    let mut game_state: GameState = GameState::MainMenu;

    // music.play("theme");
    play_sound(
        asset_manager.get_sound("theme"),
        PlaySoundParams {
            volume: 0.3,
            looped: true,
        },
    );

    info!("starte Loop");
    loop {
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
        next_frame().await
    }
}
