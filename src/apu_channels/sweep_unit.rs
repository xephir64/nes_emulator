pub struct SweepUnit {
    enabled: bool,
    divider_period: u8,
    divider: u8,
    negate: bool,
    shift_count: u8,
    reload: bool,
    ones_complement: bool,
}

impl SweepUnit {
    pub fn new(ones_complement: bool) -> Self {
        SweepUnit {
            enabled: false,
            divider_period: 0,
            divider: 0,
            negate: false,
            shift_count: 0,
            reload: false,
            ones_complement,
        }
    }

    pub fn update(&mut self, value: u8) {
        self.enabled = value & 0b1000_0000 != 0;
        self.divider_period = (value & 0b0111_0000) >> 4;
        self.negate = value & 0b0000_1000 != 0;
        self.shift_count = value & 0b0000_0111;
        self.reload = true;
    }

    pub fn target_period(&self, period: u16) -> u16 {
        let change = period >> self.shift_count;
        if self.negate {
            if self.ones_complement {
                period.saturating_sub(change.saturating_add(1))
            } else {
                period.saturating_sub(change)
            }
        } else {
            period.saturating_add(change)
        }
    }

    pub fn is_muting(&self, period: u16) -> bool {
        period < 8 || self.target_period(period) > 0x07FF
    }

    pub fn clock(&mut self, period: &mut u16) {
        if self.divider == 0 && self.enabled && self.shift_count > 0 && !self.is_muting(*period) {
            *period = self.target_period(*period) & 0x07FF;
        }

        if self.divider == 0 || self.reload {
            self.divider = self.divider_period;
            self.reload = false;
        } else {
            self.divider -= 1;
        }
    }
}
