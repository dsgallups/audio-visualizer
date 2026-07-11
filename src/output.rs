use cpal::{Device, Host};

pub struct OutputDevice {
    host: Host,
}

impl Default for OutputDevice {
    fn default() -> Self {
        let host = cpal::default_host();

        Self { host }
    }
}
