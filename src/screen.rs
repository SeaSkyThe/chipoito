#[derive(Debug)]
pub struct Screen {
    pub pixels: [bool; Screen::SIZE],
    pub draw_flag: bool,
}

impl Screen {
    pub const WIDTH: usize = 64;
    pub const HEIGHT: usize = 32;
    pub const SIZE: usize = Self::WIDTH * Self::HEIGHT;

    pub fn clear(&mut self) {
        self.pixels = [false; Self::SIZE]
    }

    pub fn new() -> Self {
        Self {
            pixels: [false; Self::SIZE],
            draw_flag: false,
        }
    }

    pub fn xor_pixel(&mut self, x: usize, y: usize) -> bool {
        let index = (y % Self::HEIGHT) * Self::WIDTH + (x % Self::WIDTH);

        let old = self.pixels[index];
        self.pixels[index] = !old;

        // return true if pixel was erased
        old && !self.pixels[index]
    }
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}
