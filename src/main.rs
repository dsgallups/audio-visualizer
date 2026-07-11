mod voice;

use std::time::Duration;

use tracing::info;

use crate::{
    instrument::Instrument,
    output::AudioStreamBuilder,
    voice::{CosineWave, SineWave, Voice},
};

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

    let voice = SineWave::default().combine_with(CosineWave::default());

    let instrument = Instrument::new(voice);

    std::thread::spawn(|| {
        let Ok(stream) = device.run(instrument) else {
            return;
        };
        _ = stream.play();
        loop {}
    });

    std::thread::sleep(Duration::from_millis(3000));

    Ok(())
}
