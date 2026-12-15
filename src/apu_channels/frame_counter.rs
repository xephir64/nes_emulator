#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameEvent {
    None,
    Quarter,
    Half,
}

pub struct FrameCounter {
    cycles: u16,
    five_step: bool,
    interrupt_inhibit: bool,
    interrupt_flag: bool,
}

impl FrameCounter {
    pub fn new() -> Self {
        Self {
            cycles: 0,
            five_step: false,
            interrupt_inhibit: false,
            interrupt_flag: false,
        }
    }

    pub fn write_control(&mut self, value: u8) -> bool {
        self.five_step = value & 0b1000_0000 != 0;
        self.interrupt_inhibit = value & 0b0100_0000 != 0;
        if self.interrupt_inhibit {
            self.interrupt_flag = false;
        }
        self.cycles = 0;
        self.five_step
    }

    pub fn clock(&mut self) -> FrameEvent {
        self.cycles = self.cycles.wrapping_add(1);

        let event = if self.five_step {
            match self.cycles {
                7457 | 22371 => FrameEvent::Quarter,
                14913 | 37281 => FrameEvent::Half,
                _ => FrameEvent::None,
            }
        } else {
            match self.cycles {
                7457 | 22371 => FrameEvent::Quarter,
                14913 => FrameEvent::Half,
                29829 => {
                    if !self.interrupt_inhibit {
                        self.interrupt_flag = true;
                    }
                    FrameEvent::Half
                }
                _ => FrameEvent::None,
            }
        };

        let reset_at = if self.five_step { 37282 } else { 29830 };
        if self.cycles >= reset_at {
            self.cycles = 0;
        }

        event
    }

    pub fn irq_pending(&self) -> bool {
        self.interrupt_flag
    }

    pub fn clear_interrupt(&mut self) {
        self.interrupt_flag = false;
    }
}
