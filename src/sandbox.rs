use std::time::Duration;

use tracing::info;

use crate::prelude::*;

pub fn run() -> anyhow::Result<()> {
    info!("Running sandbox!");
    let device = AudioStreamBuilder::default();

    // let instrument = Oscillator::new(Sine, 440., 0.);
    let instrument = Oscillator::new(Saw, Hz(440.));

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
