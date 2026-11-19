use super::actor::Actor;

pub struct Impact {
    pub actor: Actor,
    pub time: u8,
}

impl Impact {
    pub fn new(x: f32, y: f32) -> Self {
        Impact {
            actor: Actor::new(x, y, "blank".to_string()),
            time: 0,
        }
    }

    pub fn update(&mut self) {
        self.actor.sprite = format!("impact{}", (self.time / 2));

        self.time += 1;
    }
}
