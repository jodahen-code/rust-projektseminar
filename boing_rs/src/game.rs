use crate::AssetManager;
use crate::config::SCREEN_WIDTH;
use crate::gameobjects::Ball;
use crate::gameobjects::Bat;
use crate::gameobjects::Impact;
use macroquad::prelude::*;

use crate::ControlFn;
use crate::play_random_sound_once;

pub struct Game {
    pub bats: [Bat; 2],

    ball: Ball,
    pub impacts: Vec<Impact>,
    ai_offset: f32,
}

impl Game {
    pub fn new() -> Self {
        Game {
            bats: [Bat::new(0, None), Bat::new(1, None)],
            ai_offset: 0.0,
            ball: Ball::new(-1.0),
            impacts: Vec::new(),
        }
    }

    pub fn with_controls(controls: (Option<ControlFn>, Option<ControlFn>)) -> Self {
        Game {
            bats: [Bat::new(0, controls.0), Bat::new(1, controls.1)],
            ai_offset: 0.0,
            ball: Ball::new(-1.0),
            impacts: Vec::new(),
        }
    }

    pub fn draw(&self, asset_manager: &AssetManager) {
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

    pub fn update(&mut self, asset_manager: &AssetManager) {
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
            let scoring_player = if self.ball.actor.x < (SCREEN_WIDTH / 2.0) {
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
