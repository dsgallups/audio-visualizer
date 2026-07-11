use cpal::StreamConfig;

use crate::voice::{SineWave, Voice};

pub struct Instrument {
    target_frequency: f32,
    voice: Box<dyn Voice>,
}

impl Default for Instrument {
    fn default() -> Self {
        Instrument {
            target_frequency: 440.,
            voice: Box::new(SineWave::default()),
        }
    }
}

impl Instrument {
    pub fn new<V>(voice: V) -> Self
    where
        V: Voice,
    {
        Self {
            target_frequency: 440.,
            voice: Box::new(voice),
        }
    }
    pub fn next_sample(&mut self, config: &StreamConfig) -> f32 {
        self.voice.next_value(config, self.target_frequency)
    }
}
