use super::{envelope::Envelope, length_counter::LengthCounter};

const NOISE_PERIODS: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

pub struct NoiseChannel {
    enabled: bool,
    length_counter: LengthCounter,
    envelope: Envelope,
    timer: u16,
    period: u16,
    mode: bool,
    shift_register: u16,
}

impl NoiseChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            length_counter: LengthCounter::new(),
            envelope: Envelope::new(),
            timer: 0,
            period: NOISE_PERIODS[0],
            mode: false,
            shift_register: 1,
        }
    }

    pub fn write_register(&mut self, addr: u16, data: u8) {
        match addr {
            0x400C => {
                self.envelope.write_envelope(data);
                self.length_counter.set_halt(data & 0b0010_0000 != 0);
            }
            0x400E => {
                self.mode = data & 0b1000_0000 != 0;
                self.period = NOISE_PERIODS[(data & 0x0F) as usize];
            }
            0x400F => {
                if self.enabled {
                    self.length_counter.set(data);
                }
                self.envelope.set_start_flag();
            }
            _ => {}
        }
    }

    pub fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.period;
            let bit0 = self.shift_register & 1;
            let other = if self.mode {
                (self.shift_register >> 6) & 1
            } else {
                (self.shift_register >> 1) & 1
            };
            let feedback = bit0 ^ other;
            self.shift_register >>= 1;
            self.shift_register |= feedback << 14;
        } else {
            self.timer -= 1;
        }
    }

    pub fn clock_envelope(&mut self) {
        self.envelope.clock();
    }

    pub fn decrement_length_counter(&mut self) {
        self.length_counter.clock();
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length_counter.disable();
        }
    }

    pub fn length_nonzero(&self) -> bool {
        self.length_counter.is_non_zero()
    }

    pub fn generate_sample(&self) -> u8 {
        if self.enabled && self.length_counter.is_non_zero() && (self.shift_register & 1) == 0 {
            self.envelope.output()
        } else {
            0
        }
    }
}
