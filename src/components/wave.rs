use std::f32::consts::TAU;

pub trait Wave: Send + 'static {
    fn shape(&self, phase: f32) -> f32;
}

pub struct Sine;
impl Wave for Sine {
    fn shape(&self, phase: f32) -> f32 {
        (phase * TAU).sin()
    }
}

pub struct Cosine;
impl Wave for Cosine {
    fn shape(&self, phase: f32) -> f32 {
        (phase * TAU).cos()
    }
}

pub struct Saw;
impl Wave for Saw {
    fn shape(&self, phase: f32) -> f32 {
        2. * phase - 1.
    }
}

pub struct Square;
impl Wave for Square {
    fn shape(&self, phase: f32) -> f32 {
        if phase < 0.5 { 1. } else { -1. }
    }
}

pub struct Triangle;
impl Wave for Triangle {
    fn shape(&self, phase: f32) -> f32 {
        4. * (phase - 0.5).abs() - 1.
    }
}
