use cpal::StreamConfig;

use crate::voice::Voice;

pub struct SineWave {
    sample_clock: f32,
    volume: f32,
}
impl Default for SineWave {
    fn default() -> Self {
        Self {
            sample_clock: 0.,
            volume: 1.,
        }
    }
}

impl Voice for SineWave {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        let sample_rate = config.sample_rate as f32;
        self.sample_clock = (self.sample_clock + 1.0) % sample_rate;
        (self.sample_clock * frequency * 2.0 * std::f32::consts::PI / sample_rate).sin()
            * self.volume
    }
}

pub struct CosineWave {
    sample_clock: f32,
    volume: f32,
}
impl Default for CosineWave {
    fn default() -> Self {
        Self {
            sample_clock: 0.,
            volume: 1.,
        }
    }
}

impl Voice for CosineWave {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        let sample_rate = config.sample_rate as f32;
        self.sample_clock = (self.sample_clock + 1.0) % sample_rate;
        (self.sample_clock * frequency * 2.0 * std::f32::consts::PI / sample_rate).cos()
            * self.volume
    }
}
