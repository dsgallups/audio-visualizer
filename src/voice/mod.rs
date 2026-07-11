mod primitives;
pub use primitives::*;

use cpal::StreamConfig;

pub trait Voice: Send + 'static {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32;
}
