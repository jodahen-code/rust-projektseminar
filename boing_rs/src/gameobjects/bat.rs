use super::actor::Actor;
use crate::Ball;
use crate::ControlFn;
use crate::config::{MAX_AI_SPEED, SCREEN_HEIGHT, SCREEN_WIDTH};
use macroquad::prelude::*;

pub struct Bat {
    pub actor: Actor,
    player: i32,
    move_function: Option<ControlFn>,
    pub score: i32,
    pub timer: i32,
}

impl Bat {
    pub fn new(player: i32, move_function: Option<ControlFn>) -> Self {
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

    pub fn update(&mut self, ball: &Ball, ai_offset: &f32) {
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
        let x_distance: f32 = (ball.actor.x - self.actor.x).abs();

        let target_y_1: f32 = SCREEN_HEIGHT / 2.0;

        let target_y_2: f32 = ball.actor.y + ai_offset;

        let weight1: f32 = (x_distance / (SCREEN_WIDTH / 2.0)).min(1.0);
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
