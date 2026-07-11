use crate::prelude::*;

pub struct Mix {
    voices: Vec<Box<dyn Signal>>,
}

impl Mix {
    pub fn additive_saw(fundamental: f32, partials: usize) -> Self {
        let voices = (1..=partials)
            .map(|k| {
                let oscillator = Oscillator::new(Sine, fundamental * k as f32, 0.);
                Box::new(oscillator.gain(1.0 / k as f32)) as Box<dyn Signal>
            })
            .collect();
        Self { voices }
    }
}

impl Signal for Mix {
    fn tick(&mut self, ctx: &AudioContext) -> f32 {
        self.voices.iter_mut().map(|v| v.tick(ctx)).sum()
    }
}
