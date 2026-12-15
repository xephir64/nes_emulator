use super::{
    envelope::Envelope, length_counter::LengthCounter, sweep_unit::SweepUnit, timer::Timer,
};

const EIGHTH_DUTY_CYCLE: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 1];
const QUARTER_DUTY_CYCLE: [u8; 8] = [0, 0, 0, 0, 0, 0, 1, 1];
const HALF_DUTY_CYCLE: [u8; 8] = [0, 0, 0, 0, 1, 1, 1, 1];
const NEGATIVE_QUARTER_DUTY_CYCLE: [u8; 8] = [1, 1, 1, 1, 1, 1, 0, 0];

pub struct PulseChannel {
    enabled: bool,
    length_counter: LengthCounter,
    envelope: Envelope,
    sweep_unit: SweepUnit,
    timer: Timer,
    duty_cycle: [u8; 8],
}

impl PulseChannel {
    pub fn new(pulse1: bool) -> Self {
        Self {
            enabled: false,
            length_counter: LengthCounter::new(),
            envelope: Envelope::new(),
            sweep_unit: SweepUnit::new(pulse1),
            timer: Timer::new(8),
            duty_cycle: EIGHTH_DUTY_CYCLE,
        }
    }

    pub fn write_register(&mut self, addr: u16, data: u8) {
        match addr % 4 {
            0 => {
                self.duty_cycle = match data >> 6 {
                    0b00 => EIGHTH_DUTY_CYCLE,
                    0b01 => QUARTER_DUTY_CYCLE,
                    0b10 => HALF_DUTY_CYCLE,
                    0b11 => NEGATIVE_QUARTER_DUTY_CYCLE,
                    _ => unreachable!(),
                };
                self.envelope.write_envelope(data);
                self.length_counter.set_halt(data & 0b0010_0000 != 0);
            }
            1 => self.sweep_unit.update(data),
            2 => self.timer.set_period_low(data),
            3 => {
                if self.enabled {
                    self.length_counter.set(data);
                }
                self.timer.set_period_high(data);
                self.timer.reset_sequencer();
                self.envelope.set_start_flag();
            }
            _ => {}
        }
    }

    pub fn generate_sample(&self) -> u8 {
        let period = self.timer.period();
        if self.enabled
            && self.duty_cycle[self.timer.current_step] != 0
            && self.length_counter.is_non_zero()
            && !self.sweep_unit.is_muting(period)
        {
            self.envelope.output()
        } else {
            0
        }
    }

    pub fn clock_timer(&mut self) {
        self.timer.tick(true);
    }

    pub fn clock_envelope(&mut self) {
        self.envelope.clock();
    }

    pub fn clock_length_and_sweep(&mut self) {
        self.length_counter.clock();
        let mut period = self.timer.period();
        self.sweep_unit.clock(&mut period);
        self.timer.set_period(period);
    }

    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
        if !value {
            self.length_counter.disable();
        }
    }

    pub fn length_nonzero(&self) -> bool {
        self.length_counter.is_non_zero()
    }
}
