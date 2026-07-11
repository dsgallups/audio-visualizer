use cpal::StreamConfig;
use tracing::info;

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
    pub fn next_sample(&mut self, config: &StreamConfig) -> f32 {
        self.voice.next_value(config, self.target_frequency)
    }
}

pub trait Voice: Send + 'static {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32;
}

pub struct SineWave {
    sample_clock: f32,
}
impl Default for SineWave {
    fn default() -> Self {
        Self { sample_clock: 0. }
    }
}

impl Voice for SineWave {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        info!("called");
        let sample_rate = config.sample_rate as f32;
        self.sample_clock = (self.sample_clock + 1.0) % sample_rate;
        (self.sample_clock * frequency * 2.0 * std::f32::consts::PI / sample_rate).sin()
    }
}
