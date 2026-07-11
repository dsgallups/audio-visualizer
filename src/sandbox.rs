use std::time::Duration;

use tracing::info;

use crate::prelude::*;

pub fn run() -> anyhow::Result<()> {
    info!("Running sandbox!");
    let device = AudioStreamBuilder::default();

    // let voice = SineWave::default().combine_with(CosineWave::default());
    // let voice = SawWave::default().combine_with(CosineWave::default());
    // let voice = CosineWave::default().combine_with(SawWave::default());

    // let instrument = Instrument::new(voice);

    let instrument = Oscillator::new(Sine, 440., 0.);

    std::thread::spawn(|| {
        let Ok(stream) = device.run(instrument) else {
            return;
        };
        _ = stream.play();
        loop {}
    });

    std::thread::sleep(Duration::from_millis(1000));
    Ok(())
}
