mod voice;

use std::time::Duration;

use tracing::info;

use crate::{instrument::Instrument, output::AudioStreamBuilder};

mod instrument;
mod output;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    println!("Hello, world!");
    sandbox()
}

fn sandbox() -> anyhow::Result<()> {
    info!("Running sandbox!");
    let device = AudioStreamBuilder::default();

    let instrument = Instrument::default();

    let stream = device.run(instrument)?;
    stream.play()?;

    std::thread::sleep(Duration::from_millis(1000));

    Ok(())
}
