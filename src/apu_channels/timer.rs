pub struct Timer {
    counter: u16,
    period: u16,
    steps: usize,
    pub current_step: usize,
}

impl Timer {
    pub fn new(size: usize) -> Self {
        Timer {
            counter: 0,
            period: 0,
            current_step: 0,
            steps: size,
        }
    }

    pub fn tick(&mut self, step_enabled: bool) -> bool {
        if self.counter == 0 {
            self.counter = self.period;
            if step_enabled {
                self.current_step = (self.current_step + 1) % self.steps;
            }
            true
        } else {
            self.counter -= 1;
            false
        }
    }

    pub fn period(&self) -> u16 {
        self.period
    }

    pub fn set_period(&mut self, period: u16) {
        self.period = period & 0x07FF;
    }

    pub fn set_period_low(&mut self, value: u8) {
        self.period = (self.period & 0x0700) | value as u16;
    }

    pub fn set_period_high(&mut self, value: u8) {
        self.period = (self.period & 0x00FF) | ((value as u16 & 0b111) << 8);
    }

    pub fn reset_sequencer(&mut self) {
        self.current_step = 0;
    }
}
