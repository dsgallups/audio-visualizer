use std::ops::{Add, Div};

use crate::prelude::*;

/// The thing that produces a sample per tick
pub trait Signal: Send + 'static {
    type Unit;
    fn tick(&mut self, ctx: &AudioContext) -> Self::Unit;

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

impl Signal for f32 {
    type Unit = f32;
    fn tick(&mut self, _: &AudioContext) -> Self::Unit {
        *self
    }
}

// HZ
#[derive(Clone, Copy)]
pub struct Hz(pub f32);

/// A bare constant is a signal that never changes, and is what lets frequency and amplitude be signals without
/// special-casing
impl Signal for Hz {
    type Unit = Hz;
    fn tick(&mut self, _ctx: &AudioContext) -> Self {
        *self
    }
}

impl Div<f32> for Hz {
    type Output = Hz;
    fn div(self, rhs: f32) -> Self::Output {
        Hz(self.0 / rhs)
    }
}

// -- Amplitude
#[derive(Clone, Copy)]
pub struct Amplitude(pub f32);

impl Signal for Amplitude {
    type Unit = Amplitude;
    fn tick(&mut self, _ctx: &AudioContext) -> Self {
        *self
    }
}
impl std::ops::Mul<f32> for Amplitude {
    type Output = Amplitude;
    fn mul(self, rhs: f32) -> Self::Output {
        Amplitude(self.0 * rhs)
    }
}
impl Add for Amplitude {
    type Output = Amplitude;
    fn add(self, rhs: Self) -> Self::Output {
        Amplitude(self.0 + rhs.0)
    }
}

// -- Phase
#[derive(Clone, Copy)]
pub struct Phase(pub f32);

impl Phase {
    pub fn fract(self) -> Self {
        Self(self.0.fract())
    }
}

impl Add<Hz> for Phase {
    type Output = Phase;
    fn add(self, rhs: Hz) -> Self::Output {
        Phase(self.0 + rhs.0)
    }
}

impl Signal for Phase {
    type Unit = Phase;
    fn tick(&mut self, _ctx: &AudioContext) -> Self {
        *self
    }
}
