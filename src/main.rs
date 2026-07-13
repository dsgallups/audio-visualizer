use std::time::Duration;

use audio_visualizer::prelude::*;
use clap::Parser;
use tracing::info;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    input: Option<String>,
    #[arg(short, long, default_value_t = 1000)]
    sleep: u64,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    tracing_subscriber::fmt::init();
    println!("Hello, world!");

    info!("Running sandbox!");
    let device = AudioStreamBuilder::default();

    let instrument = Oscillator::new(Sine, 440.)
        .gain(0.02)
        .add(Oscillator::new(Sine, 330.).gain(0.05));

    std::thread::spawn(|| {
        let Ok(stream) = device.run(instrument) else {
            return;
        };
        _ = stream.play();
        loop {}
    });

    std::thread::sleep(Duration::from_millis(args.sleep));
    Ok(())
}
