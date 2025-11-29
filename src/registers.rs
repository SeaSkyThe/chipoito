#[derive(Debug)]
pub struct Registers {
    pub v: [u8; 16], // V0..VF
    pub i: u16,      //index register
    pub dt: u8,      // delay time register (sound and timers)
    pub st: u8,      // sound time register (sound and timers)
}

impl Registers {
    pub fn new() -> Registers {
        Registers {
            v: [0; 16],
            i: 0,
            dt: 0,
            st: 0,
        }
    }
}

impl Default for Registers {
    fn default() -> Self {
        Self::new()
    }
}
