use std::ops::Add;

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

impl<A, B> Signal for Sum<A, B>
where
    A: Signal,
    B: Signal,
    A::Unit: Add<B::Unit>,
{
    type Unit = <A::Unit as Add<B::Unit>>::Output;
    fn tick(&mut self, ctx: &AudioContext) -> Self::Unit {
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

impl<A, B> Signal for Mul<A, B>
where
    A: Signal,
    B: Signal,
    A::Unit: std::ops::Mul<B::Unit>,
{
    type Unit = <A::Unit as std::ops::Mul<B::Unit>>::Output;
    fn tick(&mut self, ctx: &AudioContext) -> Self::Unit {
        self.a.tick(ctx) * self.b.tick(ctx)
    }
}
