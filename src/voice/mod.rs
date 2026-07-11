mod primitives;
pub use primitives::*;

use cpal::StreamConfig;

pub trait Voice: Send + 'static {
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32;

    fn combine_with<O>(self, other: O) -> Additive<Self, O>
    where
        Self: Sized,
        O: Voice,
    {
        Additive::new(self, other)
    }
}

pub struct Additive<F, S> {
    first: F,
    second: S,
    num_voices: usize,
    is_root: bool,
}

impl<F, S> Additive<F, S> {
    pub fn new(first: F, second: S) -> Self {
        Self {
            first,
            second,
            num_voices: 2,
            is_root: true,
        }
    }
}

impl<T, U> Additive<T, U> {
    pub fn add<V>(self, next: V) -> Additive<V, Additive<T, U>> {
        Additive {
            first: next,
            second: Additive {
                first: self.first,
                second: self.second,
                num_voices: self.num_voices,
                is_root: false,
            },
            num_voices: self.num_voices + 1,
            is_root: true,
        }
    }
}

impl<F, S> Voice for Additive<F, S>
where
    F: Voice,
    S: Voice,
{
    fn next_value(&mut self, config: &StreamConfig, frequency: f32) -> f32 {
        let first_value = self.first.next_value(config, frequency);
        let second_value = self.second.next_value(config, frequency);

        if self.is_root {
            (first_value + second_value) / self.num_voices as f32
        } else {
            first_value + second_value
        }
    }
}
