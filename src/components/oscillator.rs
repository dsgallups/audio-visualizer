use crate::prelude::*;

pub struct Oscillator<W, F> {
    wave: W,
    phasor: Phasor<F>,
}

impl<W, F> Oscillator<W, F> {
    pub fn new(wave: W, frequency: F) -> Self {
        Self {
            wave,
            phasor: Phasor::new(frequency),
        }
    }
}

impl<W, F> Signal for Oscillator<W, F>
where
    W: Wave,
    F: Signal<Unit = Hz>,
{
    type Unit = Amplitude;
    fn tick(&mut self, ctx: &AudioContext) -> Amplitude {
        let phase = self.phasor.tick(ctx);
        self.wave.shape(phase)
    }
}
