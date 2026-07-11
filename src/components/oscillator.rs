use crate::prelude::*;

pub struct Oscillator<W, F> {
    wave: W,
    phasor: Phasor<F>,
}
impl<W> Oscillator<W, Hz> {
    pub fn new(wave: W, frequency: f32) -> Self {
        Self::new_with_phasor(wave, Phasor::new(Hz(frequency)))
    }
}

impl<W, F> Oscillator<W, F> {
    pub fn new_with_phasor(wave: W, phasor: Phasor<F>) -> Self {
        Self { wave, phasor }
    }
}

impl<W, F> Signal for Oscillator<W, F>
where
    W: Wave,
    Phasor<F>: Signal<Unit = Phase>,
{
    type Unit = Amplitude;
    fn tick(&mut self, ctx: &AudioContext) -> Amplitude {
        let phase = self.phasor.tick(ctx);
        self.wave.shape(phase)
    }
}
