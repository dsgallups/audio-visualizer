use crate::prelude::*;

/// The thing that produces a sample per tick
pub trait Signal: Send + 'static {
    fn tick(&mut self, ctx: &AudioContext) -> f32;

    fn add<B: Signal>(self, other: B) -> Sum<Self, B>
    where
        Self: Sized,
    {
        Sum::new(self, other)
    }
    fn mul<B: Signal>(self, other: B) -> Mul<Self, B>
    where
        Self: Sized,
    {
        Mul::new(self, other)
    }

    fn gain(self, amount: f32) -> Mul<Self, f32>
    where
        Self: Sized,
    {
        Mul::new(self, amount)
    }
}

/// A bare constant is a signal that never changes, and is what lets frequency and amplitude be signals without
/// special-casing
impl Signal for f32 {
    fn tick(&mut self, _ctx: &AudioContext) -> f32 {
        *self
    }
}

pub struct Noise {
    state: u32,
}
impl Signal for Noise {
    fn tick(&mut self, _ctx: &AudioContext) -> f32 {
        self.state = self
            .state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.state as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}
