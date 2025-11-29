use std::time::Instant;

use rand::Rng;

use crate::{
    keyboard::Keyboard, memory::Memory, registers::Registers, screen::Screen, stack::Stack,
};

const START_ADDR: u16 = 0x200;

#[derive(Debug)]
pub struct CPU {
    pc: u16,
    pub memory: Memory,
    registers: Registers,
    stack: Stack,
    pub keyboard: Keyboard,
    pub screen: Screen,
    #[cfg(not(target_arch = "wasm32"))]
    last_timer_update: Instant,
    waiting_for_key: Option<(usize, u8)>,
}

impl CPU {
    pub fn new() -> CPU {
        CPU {
            pc: START_ADDR,
            memory: Memory::new(),
            registers: Registers::new(),
            stack: Stack::new(),
            keyboard: Keyboard::new(),
            screen: Screen::new(),
            #[cfg(not(target_arch = "wasm32"))]
            last_timer_update: Instant::now(),
            waiting_for_key: None,
        }
    }

    pub fn tick_timers(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use std::time::Duration;
            if self.last_timer_update.elapsed() >= Duration::from_millis(16) {
                self.decrement_timers();
                self.last_timer_update = std::time::Instant::now();
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            // In WASM, JavaScript handles the 60Hz timing
            self.decrement_timers();
        }
    }

    fn decrement_timers(&mut self) {
        if self.registers.dt > 0 {
            self.registers.dt -= 1
        }

        if self.registers.st > 0 {
            self.registers.st -= 1
            // Sound output here
        }
    }

    fn fetch(&mut self) -> u16 {
        let high = self.memory.read(self.pc as usize) as u16;
        let low = self.memory.read((self.pc + 1) as usize) as u16;
        let op = (high << 8) | low;

        self.pc += 2;
        op
    }

    pub fn execute_next_instruction(&mut self) {
        // Fetch OPCode from memory
        let opcode = self.fetch();

        web_sys::console::log_1(&format!("Processing OPCODE: {:04X}", opcode).into());
        // dbg!(self.pc, format!("{:04X}", opcode));

        // Digits
        let d1 = (opcode & 0xF000) >> 12;
        let d2 = (opcode & 0x0F00) >> 8;
        let d3 = (opcode & 0x00F0) >> 4;
        let d4 = opcode & 0x000F;

        match (d1, d2, d3, d4) {
            // NOP
            (0, 0, 0, 0) => {}

            // SYS ADDR
            // (0, n0, n1, n2) => {
            //     todo!("This instruction is only used on the old computers on which Chip-8 was originally implemented. It is ignored by modern interpreters.")
            // }

            // 00E0 - CLS
            (0, 0, 0xE, 0) => self.screen.clear(),

            // 00EE - RET
            (0, 0, 0xE, 0xE) => self.pc = self.stack.pop(),

            // 1nnn - JP to addr
            (1, _, _, _) => {
                let nnn = opcode & 0x0FFF;
                self.pc = nnn;
            }

            // 2nnn - CALL addr
            (2, _, _, _) => {
                let nnn = opcode & 0x0FFF;
                self.stack.push(self.pc);
                self.pc = nnn;
            }

            // 3xkk - SE Vx, byte - skip next if Vx == kk
            (3, x, _, _) => {
                let kk = (opcode & 0x00FF) as u8;

                if self.registers.v[x as usize] == kk {
                    self.pc += 2;
                }
            }
            // 4xkk - SE Vx, byte -> skip next if Vx != kk
            (4, x, _, _) => {
                let kk = (opcode & 0x00FF) as u8;

                if self.registers.v[x as usize] != kk {
                    self.pc += 2;
                }
            }
            // 5xy0 - SE Vx, Vy -> skip next instruction if Vx = Vy
            (5, x, y, 0) => {
                if self.registers.v[x as usize] == self.registers.v[y as usize] {
                    self.pc += 2;
                }
            }

            // 6xkk - LD Vx, byte -> Set Vx = kk
            (6, x, _, _) => {
                let kk = opcode & 0x00FF;
                self.registers.v[x as usize] = kk as u8;
            }

            // 7xkk - ADD Vx, byte
            (7, x, _, _) => {
                let kk = opcode & 0x00FF;
                self.registers.v[x as usize] = self.registers.v[x as usize].wrapping_add(kk as u8);
            }

            // 8xy0 - LD Vx, Vy
            (8, x, y, 0) => {
                self.registers.v[x as usize] = self.registers.v[y as usize];
            }

            // 8xy1 - OR Vx, Vy
            (8, x, y, 1) => {
                let val = self.registers.v[x as usize] | self.registers.v[y as usize];
                self.registers.v[x as usize] = val;
            }

            // 8xy2 - AND Vx, Vy
            (8, x, y, 2) => {
                let val = self.registers.v[x as usize] & self.registers.v[y as usize];
                self.registers.v[x as usize] = val;
            }

            // 8xy3 - XOR Vx, Vy
            (8, x, y, 3) => {
                let val = self.registers.v[x as usize] ^ self.registers.v[y as usize];
                self.registers.v[x as usize] = val;
            }

            // 8xy4 - ADD Vx, Vy
            (8, x, y, 4) => {
                let (val, carry) =
                    self.registers.v[x as usize].overflowing_add(self.registers.v[y as usize]);
                self.registers.v[x as usize] = val;
                self.registers.v[0xF] = if carry { 1 } else { 0 };
            }

            // 8xy5 - SUB Vx, Vy
            (8, x, y, 5) => {
                let vx = self.registers.v[x as usize];
                let vy = self.registers.v[y as usize];

                // VF = NOT borrow  => 1 if Vx > Vy, else 0
                self.registers.v[0xF] = if vx > vy { 1 } else { 0 };

                // wrapping subtraction for the actual result
                self.registers.v[x as usize] = vx.wrapping_sub(vy);
            }

            // 8xy6 - SHR Vx {, Vy}
            (8, x, _y, 6) => {
                let vx = self.registers.v[x as usize];
                let lsb = vx & 1;

                self.registers.v[0xF] = lsb;
                self.registers.v[x as usize] = vx >> 1;
            }

            // 8xy7 - SUBN Vx, Vy
            (8, x, y, 7) => {
                let vx = self.registers.v[x as usize];
                let vy = self.registers.v[y as usize];

                // VF = NOT borrow  => 1 if Vy > Vx, else 0
                self.registers.v[0xF] = if vy > vx { 1 } else { 0 };

                // wrapping subtraction for the actual result
                self.registers.v[x as usize] = vy.wrapping_sub(vx);
            }

            // 8xyE - SHL Vx {, Vy}
            (8, x, _, 0xE) => {
                let vx = self.registers.v[x as usize];

                // VF = most significant bit before shift
                self.registers.v[0xF] = (vx >> 7) & 1;

                // Shift left by 1
                self.registers.v[x as usize] = vx << 1;
            }

            // 9xy0 - SNE Vx, Vy
            (9, x, y, 0) => {
                let vx = self.registers.v[x as usize];
                let vy = self.registers.v[y as usize];

                if vx != vy {
                    self.pc += 2; // skip next instruction
                }
            }

            // Annn - LD I, addr
            (0xA, _, _, _) => {
                let nnn = opcode & 0x0FFF;

                self.registers.i = nnn;
            }

            // Bnnn - LD I, addr
            (0xB, _, _, _) => {
                let nnn = opcode & 0x0FFF;

                self.pc = nnn + self.registers.v[0x0] as u16;
            }

            // Cxkk - RND Vx, byte
            (0xC, x, _, _) => {
                let kk = (opcode & 0x00FF) as u8;

                let rng: u8 = rand::rng().random();

                self.registers.v[x as usize] = kk & rng;
            }

            // Dxyn - DRW Vx, Vy, nibble
            (0xD, x, y, n) => {
                let vx = self.registers.v[x as usize] as usize;
                let vy = self.registers.v[y as usize] as usize;
                let sprite = self
                    .memory
                    .read_chunk(self.registers.i as usize, n as usize);

                let mut collision = false;

                for row in 0..sprite.len() {
                    let byte = sprite[row];
                    for bit in 0..8 {
                        // Sprite bit: leftmost bit is bit 7
                        let pixel_on = (byte & (0x80 >> bit)) != 0;

                        if pixel_on {
                            let px = (vx + bit) % 64;
                            let py = (vy + row) % 32;

                            if self.screen.xor_pixel(px, py) {
                                collision = true;
                            }
                        }
                    }
                }

                self.registers.v[0xF] = if collision { 1 } else { 0 };
                self.screen.draw_flag = true;
            }

            // Ex9E - SKP Vx
            (0xE, x, 0x9, 0xE) => {
                let vx = self.registers.v[x as usize] as usize;
                if self.keyboard.keys[vx] {
                    // If is pressed
                    self.pc += 2;
                }
            }

            // ExA1 - SKNP Vx
            (0xE, x, 0xA, 0x1) => {
                let vx = self.registers.v[x as usize] as usize;
                if !self.keyboard.keys[vx] {
                    // If is pressed
                    self.pc += 2;
                }
            }

            // Fx07 - LD Vx, DT
            (0xF, x, 0x0, 0x7) => {
                self.registers.v[x as usize] = self.registers.dt;
            }

            // Fx0A - LD Vx, K
            (0xF, x, 0x0, 0xA) => {
                if let Some((reg, pressed_key)) = self.waiting_for_key {
                    // We're waiting for the key to be released
                    if !self.keyboard.keys[pressed_key as usize] {
                        // Key released! Store and continue
                        self.registers.v[reg] = pressed_key;
                        self.waiting_for_key = None;
                    } else {
                        // Still pressed, wait
                        self.pc -= 2;
                    }
                } else {
                    // Check for a key press
                    if let Some(key) = self.keyboard.get_pressed_key() {
                        // Key pressed! Wait for release
                        self.waiting_for_key = Some((x as usize, key));
                        self.pc -= 2;
                    } else {
                        // No key pressed, wait
                        self.pc -= 2;
                    }
                }
            }
            // Fx15 - LD DT, Vx
            (0xF, x, 0x1, 0x5) => {
                self.registers.dt = self.registers.v[x as usize];
            }
            // Fx18 - LD ST, Vx
            (0xF, x, 0x1, 0x8) => {
                self.registers.st = self.registers.v[x as usize];
            }
            // Fx1E - ADD I, Vx
            (0xF, x, 0x1, 0xE) => {
                self.registers.i = self
                    .registers
                    .i
                    .wrapping_add(self.registers.v[x as usize] as u16);
            }
            // Fx29 - LD F, Vx
            (0xF, x, 0x2, 0x9) => {
                let digit = self.registers.v[x as usize] as u16;
                self.registers.i = digit * 5;
            }

            // Fx33 - LD B, Vx
            (0xF, x, 0x3, 0x3) => {
                let vx = self.registers.v[x as usize];

                self.memory.write(self.registers.i as usize, vx / 100);
                self.memory
                    .write((self.registers.i + 1) as usize, (vx % 100) / 10);
                self.memory.write((self.registers.i + 2) as usize, vx % 10);
            }

            // Fx55 - LD [I], Vx
            (0xF, x, 0x5, 0x5) => {
                let start = self.registers.i as usize;
                for idx in 0..=x as usize {
                    self.memory.write(start + idx, self.registers.v[idx]);
                }
            }

            // Fx65 - LD Vx, [I]
            (0xF, x, 0x6, 0x5) => {
                let start = self.registers.i as usize;
                for idx in 0..=x as usize {
                    self.registers.v[idx] = self.memory.read(start + idx);
                }
            }

            (_, _, _, _) => {
                web_sys::console::log_1(&format!("Unimplemented OPCODE: {:04X}", opcode).into());
                print!("Unimplemented OPCODE: {:04X}", opcode);
                // unimplemented!("Unimplemented opcode: {:#04x}", opcode)
            }
        }
    }
}

impl Default for CPU {
    fn default() -> Self {
        CPU::new()
    }
}
