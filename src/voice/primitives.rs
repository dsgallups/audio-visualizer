#![allow(dead_code)]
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

fn phase(sample_clock: f32, frequency: f32, sample_rate: f32) -> f32 {
    (sample_clock * frequency / sample_rate).fract()
}

pub struct SawWave {
    sample_clock: f32,
    volume: f32,
}
impl Default for SawWave {
    fn default() -> Self {
        Self {
            sample_clock: 0.,
            volume: 1.,
        }
    }
}

impl Voice for SawWave {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        let sample_rate = config.sample_rate as f32;
        self.sample_clock = (self.sample_clock + 1.0) % sample_rate;
        (2.0 * phase(self.sample_clock, frequency, sample_rate) - 1.0) * self.volume
    }
}

pub struct SquareWave {
    sample_clock: f32,
    volume: f32,
}
impl Default for SquareWave {
    fn default() -> Self {
        Self {
            sample_clock: 0.,
            volume: 1.,
        }
    }
}

impl Voice for SquareWave {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        let sample_rate = config.sample_rate as f32;
        self.sample_clock = (self.sample_clock + 1.0) % sample_rate;
        let value = if phase(self.sample_clock, frequency, sample_rate) < 0.5 {
            1.0
        } else {
            -1.0
        };
        value * self.volume
    }
}

pub struct TriangleWave {
    sample_clock: f32,
    volume: f32,
}
impl Default for TriangleWave {
    fn default() -> Self {
        Self {
            sample_clock: 0.,
            volume: 1.,
        }
    }
}

impl Voice for TriangleWave {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        let sample_rate = config.sample_rate as f32;
        self.sample_clock = (self.sample_clock + 1.0) % sample_rate;
        let phase = phase(self.sample_clock, frequency, sample_rate);
        (4.0 * (phase - 0.5).abs() - 1.0) * self.volume
    }
}
