use crate::prelude::*;

pub struct Phasor<F> {
    frequency: F,
    phase: f32,
}

impl<F: Signal> Signal for Phasor<F> {
    fn tick(&mut self, ctx: &AudioContext) -> f32 {
        todo!()
    }
}
