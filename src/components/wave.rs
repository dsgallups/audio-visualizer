use std::f32::consts::TAU;

use crate::components::{Amplitude, Phase};

pub trait Wave: Send + 'static {
    fn shape(&self, phase: Phase) -> Amplitude;
}

pub struct Sine;
impl Wave for Sine {
    fn shape(&self, phase: Phase) -> Amplitude {
        Amplitude((phase.0 * TAU).sin())
    }
}

pub struct Cosine;
impl Wave for Cosine {
    fn shape(&self, phase: Phase) -> Amplitude {
        Amplitude((phase.0 * TAU).cos())
    }
}

pub struct Saw;
impl Wave for Saw {
    fn shape(&self, phase: Phase) -> Amplitude {
        Amplitude(2. * phase.0 - 1.)
    }
}

pub struct Square;
impl Wave for Square {
    fn shape(&self, phase: Phase) -> Amplitude {
        Amplitude(if phase.0 < 0.5 { 1. } else { -1. })
    }
}

pub struct Triangle;
impl Wave for Triangle {
    fn shape(&self, phase: Phase) -> Amplitude {
        Amplitude(4. * (phase.0 - 0.5).abs() - 1.)
    }
}
