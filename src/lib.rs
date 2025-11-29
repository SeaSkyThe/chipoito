pub mod keyboard;
pub mod memory;
pub mod registers;
pub mod screen;
pub mod stack;

pub mod cpu;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const SCALE: u32 = 10;
const WIDTH: u32 = 64;
const HEIGHT: u32 = 32;

#[wasm_bindgen]
pub struct Chip8Emulator {
    cpu: crate::cpu::CPU,
    ctx: CanvasRenderingContext2d,
}

#[wasm_bindgen]
impl Chip8Emulator {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<Chip8Emulator, JsValue> {
        let window = web_sys::window().ok_or("no window")?;
        let document = window.document().ok_or("no document")?;
        let canvas = document
            .get_element_by_id(canvas_id)
            .ok_or("canvas not found")?
            .dyn_into::<HtmlCanvasElement>()?;

        canvas.set_width(WIDTH * SCALE);
        canvas.set_height(HEIGHT * SCALE);

        let ctx = canvas
            .get_context("2d")?
            .ok_or("no 2d context")?
            .dyn_into::<CanvasRenderingContext2d>()?;

        Ok(Chip8Emulator {
            cpu: crate::cpu::CPU::new(),
            ctx,
        })
    }

    pub fn load_rom(&mut self, rom_data: &[u8]) -> Result<(), JsValue> {
        self.cpu
            .memory
            .load_rom_bytes(rom_data)
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn tick(&mut self) {
        self.cpu.execute_next_instruction();
    }

    pub fn tick_timers(&mut self) {
        self.cpu.tick_timers();
    }

    pub fn render(&mut self) {
        // Clear canvas
        self.ctx.set_fill_style_str("#000000");
        self.ctx
            .fill_rect(0.0, 0.0, (WIDTH * SCALE) as f64, (HEIGHT * SCALE) as f64);

        // Draw pixels
        self.ctx.set_fill_style_str("#FFFFFF");

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let idx = (y * WIDTH + x) as usize;
                if self.cpu.screen.pixels[idx] {
                    self.ctx.fill_rect(
                        (x * SCALE) as f64,
                        (y * SCALE) as f64,
                        SCALE as f64,
                        SCALE as f64,
                    );
                }
            }
        }
    }

    pub fn key_down(&mut self, key: &str) {
        if let Some(k) = Self::map_key(key) {
            self.cpu.keyboard.press(k);
        }
    }

    pub fn key_up(&mut self, key: &str) {
        if let Some(k) = Self::map_key(key) {
            self.cpu.keyboard.release(k);
        }
    }

    fn map_key(key: &str) -> Option<usize> {
        match key {
            "1" => Some(0x1),
            "2" => Some(0x2),
            "3" => Some(0x3),
            "4" => Some(0xC),
            "q" | "Q" => Some(0x4),
            "w" | "W" => Some(0x5),
            "e" | "E" => Some(0x6),
            "r" | "R" => Some(0xD),
            "a" | "A" => Some(0x7),
            "s" | "S" => Some(0x8),
            "d" | "D" => Some(0x9),
            "f" | "F" => Some(0xE),
            "z" | "Z" => Some(0xA),
            "x" | "X" => Some(0x0),
            "c" | "C" => Some(0xB),
            "v" | "V" => Some(0xF),
            _ => None,
        }
    }
}
