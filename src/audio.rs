use sdl2::audio::{AudioCallback, AudioSpecDesired};
use std::sync::{Arc, Mutex};

pub struct AudioBuffer {
    data: Vec<i16>,
    write_pos: usize,
    read_pos: usize,
    len: usize,
}

impl AudioBuffer {
    pub fn new(capacity: usize) -> Self {
        AudioBuffer {
            data: vec![0; capacity],
            write_pos: 0,
            read_pos: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, samples: &[i16]) {
        for &sample in samples {
            self.data[self.write_pos] = sample;
            self.write_pos = (self.write_pos + 1) % self.data.len();
            if self.len < self.data.len() {
                self.len += 1;
            } else {
                self.read_pos = (self.read_pos + 1) % self.data.len();
            }
        }
    }

    pub fn read(&mut self) -> i16 {
        if self.len == 0 {
            return 0;
        }
        let sample = self.data[self.read_pos];
        self.read_pos = (self.read_pos + 1) % self.data.len();
        self.len -= 1;
        sample
    }

    pub fn available(&self) -> usize {
        self.len
    }
}

pub struct NesAudioCallback {
    buffer: Arc<Mutex<AudioBuffer>>,
}

impl NesAudioCallback {
    pub fn new(capacity: usize) -> (Self, Arc<Mutex<AudioBuffer>>) {
        let buffer = Arc::new(Mutex::new(AudioBuffer::new(capacity)));
        let callback = NesAudioCallback {
            buffer: Arc::clone(&buffer),
        };
        (callback, buffer)
    }
}

impl AudioCallback for NesAudioCallback {
    type Channel = i16;

    fn callback(&mut self, out: &mut [i16]) {
        let mut buf = self.buffer.lock().unwrap();
        for dst in out.iter_mut() {
            *dst = buf.read();
        }
    }
}

pub fn create_audio_device(
    audio_subsystem: &sdl2::AudioSubsystem,
) -> Result<(sdl2::audio::AudioDevice<NesAudioCallback>, Arc<Mutex<AudioBuffer>>), String> {
    let desired_spec = AudioSpecDesired {
        freq: Some(44100),
        channels: Some(2),
        samples: None,
    };

    let (callback, buffer) = NesAudioCallback::new(88200);

    let device = audio_subsystem.open_playback(None, &desired_spec, |_spec| callback)?;

    device.resume();

    Ok((device, buffer))
}
