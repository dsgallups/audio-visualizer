use anyhow::Context;
use cpal::{
    Device, ErrorKind, FromSample, Host, I24, OutputCallbackInfo, SampleFormat, SizedSample,
    Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use crate::instrument::Instrument;

pub struct AudioStreamBuilder {
    host: Host,
}

impl Default for AudioStreamBuilder {
    fn default() -> Self {
        let host = cpal::default_host();

        Self { host }
    }
}

impl AudioStreamBuilder {
    pub fn run(self, instrument: Instrument) -> anyhow::Result<()> {
        let device = self.host.default_output_device().context("Valid device")?;

        let config = device
            .default_output_config()
            .context("A valid output config")?;

        let stream = match config.sample_format() {
            SampleFormat::I8 => run::<i8>(&device, config.into(), instrument),
            SampleFormat::I16 => run::<i16>(&device, config.into(), instrument),
            SampleFormat::I24 => run::<I24>(&device, config.into(), instrument),
            SampleFormat::I32 => run::<i32>(&device, config.into(), instrument),
            SampleFormat::I64 => run::<i64>(&device, config.into(), instrument),
            SampleFormat::U8 => run::<u8>(&device, config.into(), instrument),
            SampleFormat::U16 => run::<u16>(&device, config.into(), instrument),
            SampleFormat::U32 => run::<u32>(&device, config.into(), instrument),
            SampleFormat::U64 => run::<u64>(&device, config.into(), instrument),
            SampleFormat::F32 => run::<f32>(&device, config.into(), instrument),
            SampleFormat::F64 => run::<f64>(&device, config.into(), instrument),
            sample_format => panic!("Unsupported sample format '{sample_format}'"),
        }?;

        stream.play()?;

        Ok(())
    }
}

fn run<T>(
    device: &Device,
    config: StreamConfig,
    mut instrument: Instrument,
) -> anyhow::Result<Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _info: &OutputCallbackInfo| {
            handle_data_callback(data, &config, &mut instrument);
        },
        |err: cpal::Error| {
            //
            match err.kind() {
                ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied => {
                    eprintln!("{err}")
                }
                _ => eprintln!("Stream error: {err}"),
            }
        },
        None,
    )?;

    Ok(stream)
}

fn handle_data_callback<T>(data: &mut [T], config: &StreamConfig, instrument: &mut Instrument)
where
    T: SizedSample + FromSample<f32>,
{
    for frame in data.chunks_mut(config.channels as usize) {
        let value: T = T::from_sample(instrument.next_sample(config));

        for sample in frame.iter_mut() {
            *sample = value;
        }
    }
}
