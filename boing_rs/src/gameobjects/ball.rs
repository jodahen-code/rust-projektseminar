use super::{Actor, Bat, Impact};
use crate::AssetManager;
use crate::config::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::play_random_sound_once;
use macroquad::prelude::*;

fn normalised(x: f32, y: f32) -> (f32, f32) {
    // Return a unit vector
    // Get length of vector (x,y) - math.hypot uses Pythagoras' theorem to get length of hypotenuse
    // of right-angle triangle with sides of length x and y
    let length = x.hypot(y);
    (x / length, y / length)
}

pub struct Ball {
    pub actor: Actor,
    dx: f32,
    dy: f32,
    speed: f32,
}

impl Ball {
    pub fn new(dx: f32) -> Self {
        Ball {
            actor: Actor::new(SCREEN_WIDTH / 2.0, SCREEN_HEIGHT / 2.0, "ball".to_string()),
            dx,
            dy: 0.0,
            speed: 300.0, // is in pixels per second
        }
    }

    pub fn update(
        &mut self,
        bats: &mut [Bat; 2],
        impacts: &mut Vec<Impact>,
        ai_offset: &mut f32,
        asset_manager: &AssetManager,
    ) {
        let delta_time: f32 = get_frame_time();
        let center_x: f32 = SCREEN_WIDTH / 2.0;
        let center_y: f32 = SCREEN_HEIGHT / 2.0;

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

        // which bat plane (left or right side)
        let (collision_x, bat) = if new_x < center_x {
            (center_x - 344.0, &mut bats[0])
        } else {
            (center_x + 344.0, &mut bats[1])
        };

        // check if ball crossed bat plane
        let crossed_bat = if new_x < original_x {
            original_x > collision_x && new_x <= collision_x
        } else {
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
                    collision_x
                } else {
                    collision_x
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

                *ai_offset = rand::gen_range(-10.0, 11.0);

                bat.timer = 20;

                // Sound play for impact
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

        // check collision with top or bottom of the arena
        if (self.actor.y - center_y).abs() > 220.0 {
            // y-position of collision
            let collision_y: f32 = if (self.actor.y - center_y) > 0.0 {
                SCREEN_HEIGHT - 20.0
            } else {
                20.0
            };

            let t: f32 = (collision_y - original_y) / dy;

            // is the collision with top or bottom
            let collision_x: f32 = original_x + t * dx;

            self.actor.x = collision_x;
            self.actor.y = collision_y;

            // bounce off wall
            self.dy = -self.dy;

            impacts.push(Impact::new(self.actor.x, self.actor.y));

            // Sound effect
            play_random_sound_once("bounce", asset_manager, 5);
            play_random_sound_once("bounce_synth", asset_manager, 1);
        }
    }

    pub fn out(&self) -> bool {
        self.actor.x < 0.0 || self.actor.x > SCREEN_WIDTH
    }
}
