use crate::apu_channels::{
    frame_counter::{FrameCounter, FrameEvent},
    noise_channel::NoiseChannel,
    pulse_channel::PulseChannel,
    triangle_channel::TriangleChannel,
};

const CPU_CLOCK_RATE: f32 = 1_789_773.0;
const SAMPLE_RATE: f32 = 44_100.0;
const CYCLES_PER_SAMPLE: f32 = CPU_CLOCK_RATE / SAMPLE_RATE;

pub struct Apu {
    pulse1: PulseChannel,
    pulse2: PulseChannel,
    triangle: TriangleChannel,
    noise: NoiseChannel,
    frame_counter: FrameCounter,

    odd_cycle: bool,
    sample_timer: f32,
    buffer: Vec<i16>,
}

impl Apu {
    pub fn new() -> Self {
        Self {
            pulse1: PulseChannel::new(true),
            pulse2: PulseChannel::new(false),
            triangle: TriangleChannel::new(),
            noise: NoiseChannel::new(),
            frame_counter: FrameCounter::new(),
            odd_cycle: false,
            sample_timer: 0.0,
            buffer: Vec::new(),
        }
    }

    fn generate_sample(&self) -> f32 {
        let pulse_out =
            (self.pulse1.generate_sample() as f32 + self.pulse2.generate_sample() as f32) * 0.00752;
        let tnd_out = self.triangle.generate_sample() as f32 * 0.00851
            + self.noise.generate_sample() as f32 * 0.00494;
        (pulse_out + tnd_out).clamp(0.0, 1.0)
    }

    fn clock_quarter_frame(&mut self) {
        self.pulse1.clock_envelope();
        self.pulse2.clock_envelope();
        self.noise.clock_envelope();
        self.triangle.clock_linear_counter();
    }

    fn clock_half_frame(&mut self) {
        self.clock_quarter_frame();
        self.pulse1.clock_length_and_sweep();
        self.pulse2.clock_length_and_sweep();
        self.triangle.decrement_length_counter();
        self.noise.decrement_length_counter();
    }

    fn clock_cpu_cycle(&mut self) {
        self.triangle.tick_sequencer();

        if self.odd_cycle {
            self.pulse1.clock_timer();
            self.pulse2.clock_timer();
            self.noise.clock_timer();
        }
        self.odd_cycle = !self.odd_cycle;

        match self.frame_counter.clock() {
            FrameEvent::Quarter => self.clock_quarter_frame(),
            FrameEvent::Half => self.clock_half_frame(),
            FrameEvent::None => {}
        }

        self.sample_timer += 1.0;
        if self.sample_timer >= CYCLES_PER_SAMPLE {
            self.sample_timer -= CYCLES_PER_SAMPLE;
            let sample = self.generate_sample();
            let sample_i16 = ((sample - 0.5) * 24_000.0) as i16;
            // SDL is opened as stereo: duplicate the mono NES mix.
            self.buffer.push(sample_i16);
            self.buffer.push(sample_i16);
        }
    }

    pub fn tick(&mut self, cpu_cycles: u8) {
        for _ in 0..cpu_cycles {
            self.clock_cpu_cycle();
        }
    }

    pub fn take_samples(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.buffer)
    }

    pub fn irq_pending(&self) -> bool {
        self.frame_counter.irq_pending()
    }

    pub fn write_register(&mut self, addr: u16, data: u8) {
        match addr {
            0x4000..=0x4003 => self.pulse1.write_register(addr, data),
            0x4004..=0x4007 => self.pulse2.write_register(addr, data),
            0x4008..=0x400B => self.triangle.write_register(addr, data),
            0x400C..=0x400F => self.noise.write_register(addr, data),
            0x4015 => {
                self.pulse1.set_enabled(data & 0b0000_0001 != 0);
                self.pulse2.set_enabled(data & 0b0000_0010 != 0);
                self.triangle.set_enabled(data & 0b0000_0100 != 0);
                self.noise.set_enabled(data & 0b0000_1000 != 0);
            }
            0x4017 => {
                if self.frame_counter.write_control(data) {
                    self.clock_half_frame();
                }
            }
            _ => {}
        }
    }

    pub fn read_status(&mut self) -> u8 {
        let mut status = 0u8;
        if self.pulse1.length_nonzero() {
            status |= 0b0000_0001;
        }
        if self.pulse2.length_nonzero() {
            status |= 0b0000_0010;
        }
        if self.triangle.length_nonzero() {
            status |= 0b0000_0100;
        }
        if self.noise.length_nonzero() {
            status |= 0b0000_1000;
        }
        if self.frame_counter.irq_pending() {
            status |= 0b0100_0000;
        }
        self.frame_counter.clear_interrupt();
        status
    }
}
