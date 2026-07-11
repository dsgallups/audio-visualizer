use crate::prelude::*;

pub struct Mix {
    voices: Vec<Box<dyn Signal<Unit = Amplitude>>>,
}

impl Mix {
    pub fn additive_saw(fundamental: f32, partials: usize) -> Self {
        let voices = (1..=partials)
            .map(|k| {
                let oscillator = Oscillator::new(Sine, Hz(fundamental * k as f32));
                // let output = oscillator.tick(&check);

                // let gainer = oscillator.gain(1.0 / k as f32);
                // let output = gainer.tick(&check);
                Box::new(oscillator.gain(1.0 / k as f32)) as Box<dyn Signal<Unit = Amplitude>>
            })
            .collect();
        Self { voices }
    }
}

impl Signal for Mix {
    type Unit = Amplitude;
    fn tick(&mut self, ctx: &AudioContext) -> Amplitude {
        Amplitude(self.voices.iter_mut().map(|v| v.tick(ctx).0).sum())
    }
}
