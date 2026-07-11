mod components;
mod context;
mod mix;
mod output;
mod sandbox;

pub mod prelude {
    pub use crate::components::*;
    pub use crate::context::*;
    pub use crate::output::*;
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    println!("Hello, world!");
    sandbox::run()
}
