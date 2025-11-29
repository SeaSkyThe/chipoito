#[derive(Debug)]
pub struct Keyboard {
    pub keys: [bool; 16],
}

impl Keyboard {
    pub fn new() -> Keyboard {
        Keyboard { keys: [false; 16] }
    }

    pub fn press(&mut self, key: usize) {
        if !(0..=15).contains(&key) {
            return;
        }
        self.keys[key] = true;
    }

    pub fn release(&mut self, key: usize) {
        if !(0..=15).contains(&key) {
            return;
        }
        self.keys[key] = false;
    }

    pub fn get_pressed_key(&self) -> Option<u8> {
        for (k, &pressed) in self.keys.iter().enumerate() {
            if pressed {
                return Some(k as u8);
            }
        }
        None
    }
}

impl Default for Keyboard {
    fn default() -> Self {
        Self::new()
    }
}
