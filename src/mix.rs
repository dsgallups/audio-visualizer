use crate::prelude::*;

pub struct Mix {
    voices: Vec<Box<dyn Signal>>,
}

impl Signal for Mix {
    fn tick(&mut self, ctx: &AudioContext) -> f32 {
        self.voices.iter_mut().map(|v| v.tick(ctx)).sum()
    }
}
