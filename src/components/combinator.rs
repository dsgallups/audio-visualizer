use crate::prelude::*;

pub struct Sum<A, B> {
    a: A,
    b: B,
}
impl<A, B> Sum<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Self {
            a: first,
            b: second,
        }
    }
}

impl<A: Signal, B: Signal> Signal for Sum<A, B> {
    fn tick(&mut self, ctx: &AudioContext) -> f32 {
        self.a.tick(ctx) + self.b.tick(ctx)
    }
}

pub struct Mul<A, B> {
    a: A,
    b: B,
}
impl<A, B> Mul<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Self {
            a: first,
            b: second,
        }
    }
}

impl<A: Signal, B: Signal> Signal for Mul<A, B> {
    fn tick(&mut self, ctx: &AudioContext) -> f32 {
        self.a.tick(ctx) * self.b.tick(ctx)
    }
}
