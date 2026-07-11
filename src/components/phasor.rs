use crate::prelude::*;

pub struct Phasor<F> {
    frequency: F,
    phase: Phase,
}
impl<F> Phasor<F> {
    pub fn new(frequency: F) -> Self {
        Self {
            frequency,
            phase: Phase(0.),
        }
    }
    pub fn new_with_phase(frequency: F, phase: Phase) -> Self {
        Self { frequency, phase }
    }
}

impl<F> Signal for Phasor<F>
where
    F: Signal<Unit = Hz>,
{
    type Unit = Phase;
    fn tick(&mut self, ctx: &AudioContext) -> Phase {
        let current = self.phase;
        let frequency = self.frequency.tick(ctx);
        self.phase = (self.phase + frequency / ctx.sample_rate).fract();
        current
    }
}
