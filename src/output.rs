use anyhow::Context;
use cpal::{
    Device, ErrorKind, FromSample, Host, I24, OutputCallbackInfo, SampleFormat, SizedSample,
    Stream, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use tracing::{error, info};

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
    pub fn run(self, instrument: Instrument) -> anyhow::Result<AudioStream> {
        let device = self.host.default_output_device().context("Valid device")?;

        info!("Output device: {}", device.id()?);

        let config = device
            .default_output_config()
            .context("A valid output config")?;
        info!("Stream config: {:?}", config);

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

        info!("playing stream!");
        Ok(AudioStream { inner: stream })
    }
}

pub struct AudioStream {
    inner: Stream,
}
impl AudioStream {
    pub fn play(&self) -> anyhow::Result<()> {
        self.inner.play()?;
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
            info!("here");
            handle_data_callback(data, &config, &mut instrument);
        },
        |err: cpal::Error| {
            //
            match err.kind() {
                ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied => {
                    error!("{err}")
                }
                _ => error!("Stream error: {err}"),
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
    info!("called data callback");
    for frame in data.chunks_mut(config.channels as usize) {
        let value: T = T::from_sample(instrument.next_sample(config));

        for sample in frame.iter_mut() {
            *sample = value;
        }
    }
}
