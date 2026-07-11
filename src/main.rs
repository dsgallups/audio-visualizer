use crate::{instrument::Instrument, output::AudioStreamBuilder};

mod instrument;
mod output;

fn main() -> anyhow::Result<()> {
    println!("Hello, world!");
    sandbox()
}

fn sandbox() -> anyhow::Result<()> {
    let device = AudioStreamBuilder::default();

    let instrument = Instrument::default();

    device.run(instrument)?;

    Ok(())
}
