use std::{fs::File, io::Read};

const RAM_SIZE: usize = 4096;
const START_ADDRESS: usize = 0x200;

#[derive(Debug)]
pub struct Memory {
    ram: [u8; RAM_SIZE],
}

impl Memory {
    pub fn new() -> Self {
        let mut mem = Self { ram: [0; RAM_SIZE] };

        // Store FONTSET between 0x000 to 0x1FF (reserved area)
        const FONTSET: [u8; 80] = [
            0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
            0x20, 0x60, 0x20, 0x20, 0x70, // 1
            0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
            0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
            0x90, 0x90, 0xF0, 0x10, 0x10, // 4
            0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
            0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
            0xF0, 0x10, 0x20, 0x40, 0x40, // 7
            0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
            0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
            0xF0, 0x90, 0xF0, 0x90, 0x90, // A
            0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
            0xF0, 0x80, 0x80, 0x80, 0xF0, // C
            0xE0, 0x90, 0x90, 0x90, 0xE0, // D
            0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
            0xF0, 0x80, 0xF0, 0x80, 0x80, // F
        ];

        mem.ram[..80].copy_from_slice(&FONTSET);

        mem
    }

    pub fn load_rom_bytes(&mut self, data: &[u8]) -> std::io::Result<()> {
        for (i, &byte) in data.iter().enumerate() {
            if START_ADDRESS + i < RAM_SIZE {
                self.ram[START_ADDRESS + i] = byte;
            }
        }
        Ok(())
    }

    pub fn read_chunk(&self, addr: usize, len: usize) -> &[u8] {
        let end = addr + len;
        &self.ram[addr..end]
    }

    pub fn read(&self, addr: usize) -> u8 {
        self.ram[addr]
    }

    pub fn write(&mut self, addr: usize, value: u8) {
        self.ram[addr] = value;
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}
