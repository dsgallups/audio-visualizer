mod output;

fn main() -> anyhow::Result<()> {
    println!("Hello, world!");
    sandbox()
}

fn sandbox() -> anyhow::Result<()> {
    let host = cpal::default_host();

    Ok(())
}
