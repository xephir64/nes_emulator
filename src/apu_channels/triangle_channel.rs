use crate::apu_channels::{length_counter::LengthCounter, timer::Timer};

const TRIANGLE_WAVE: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
    12, 13, 14, 15,
];

pub struct TriangleChannel {
    enabled: bool,
    length_counter: LengthCounter,
    timer: Timer,
    linear_counter: u8,
    linear_counter_reload: u8,
    linear_reload_flag: bool,
    control_flag: bool,
}

impl TriangleChannel {
    pub fn new() -> Self {
        TriangleChannel {
            enabled: false,
            length_counter: LengthCounter::new(),
            timer: Timer::new(TRIANGLE_WAVE.len()),
            linear_counter: 0,
            linear_counter_reload: 0,
            linear_reload_flag: false,
            control_flag: false,
        }
    }

    pub fn write_register(&mut self, addr: u16, data: u8) {
        match addr {
            0x4008 => {
                self.control_flag = data & 0b1000_0000 != 0;
                self.length_counter.set_halt(self.control_flag);
                self.linear_counter_reload = data & 0b0111_1111;
            }
            0x400A => {
                self.timer.set_period_low(data);
            }
            0x400B => {
                self.timer.set_period_high(data);
                if self.enabled {
                    self.length_counter.set(data);
                }
                self.linear_reload_flag = true;
            }
            _ => {}
        }
    }

    pub fn tick_sequencer(&mut self) {
        let active = self.linear_counter > 0 && self.length_counter.is_non_zero();
        // Periods of 0 or 1 are ultrasonic and would alias badly.
        if self.timer.period() >= 2 {
            self.timer.tick(active);
        }
    }

    pub fn clock_linear_counter(&mut self) {
        if self.linear_reload_flag {
            self.linear_counter = self.linear_counter_reload;
        } else if self.linear_counter > 0 {
            self.linear_counter -= 1;
        }
        if !self.control_flag {
            self.linear_reload_flag = false;
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.length_counter.disable();
        }
    }

    pub fn decrement_length_counter(&mut self) {
        self.length_counter.clock();
    }

    pub fn length_nonzero(&self) -> bool {
        self.length_counter.is_non_zero()
    }

    pub fn generate_sample(&self) -> u8 {
        if !self.enabled || !self.length_counter.is_non_zero() || self.linear_counter == 0 {
            return 0;
        }
        TRIANGLE_WAVE[self.timer.current_step]
    }
}
