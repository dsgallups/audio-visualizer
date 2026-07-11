use crate::prelude::*;

pub struct Oscillator<W, F> {
    wave: W,
    phasor: Phasor<F>,
}

impl<W, F> Oscillator<W, F> {
    pub fn new(wave: W, frequency: F, phase: f32) -> Self {
        Self {
            wave,
            phasor: Phasor::new(frequency, phase),
        }
    }
}

impl<W: Wave, F: Signal> Signal for Oscillator<W, F> {
    fn tick(&mut self, ctx: &AudioContext) -> f32 {
        let phase = self.phasor.tick(ctx);
        self.wave.shape(phase)
    }
}
