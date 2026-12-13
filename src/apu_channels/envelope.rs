pub struct Envelope {
    constant_volume: bool,
    volume: u8,
    loop_envelope: bool,
    start_flag: bool,
    decay_level: u8,
    divider: u8,
}

impl Envelope {
    pub fn new() -> Self {
        Envelope {
            constant_volume: false,
            volume: 0,
            loop_envelope: false,
            start_flag: false,
            decay_level: 0,
            divider: 0,
        }
    }

    pub fn clock(&mut self) {
        if self.start_flag {
            self.start_flag = false;
            self.decay_level = 15;
            self.divider = self.volume;
        } else if self.divider == 0 {
            self.divider = self.volume;
            if self.decay_level == 0 {
                if self.loop_envelope {
                    self.decay_level = 15;
                }
            } else {
                self.decay_level -= 1;
            }
        } else {
            self.divider -= 1;
        }
    }

    pub fn write_envelope(&mut self, value: u8) {
        self.loop_envelope = value & 0b0010_0000 != 0;
        self.constant_volume = value & 0b0001_0000 != 0;
        self.volume = value & 0x0F;
    }

    pub fn output(&self) -> u8 {
        if self.constant_volume {
            self.volume
        } else {
            self.decay_level
        }
    }

    pub fn set_start_flag(&mut self) {
        self.start_flag = true;
    }
}
