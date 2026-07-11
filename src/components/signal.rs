use crate::context::AudioContext;

/// The thing that produces a sample per tick
pub trait Signal: Send + 'static {
    fn tick(&mut self, ctx: &AudioContext) -> f32;
}

/// A bare constant is a signal that never changes, and is what lets frequency and amplitude be signals without
/// special-casing
impl Signal for f32 {
    fn tick(&mut self, _ctx: &AudioContext) -> f32 {
        *self
    }
}
