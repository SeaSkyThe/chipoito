import init, { Chip8Emulator } from './pkg/chipoito.js';

let emulator = null;
let animationId = null;
let isPaused = false;
let romData = null;   // <— Stores currently loaded ROM bytes
let lastTime = 0;

let lastTimerUpdate = 0;
let accumulator = 0;
const CPU_HZ = 600;          // recommended CPU speed
const TIMER_HZ = 60;         // CHIP-8 timers tick at 60Hz
const MS_PER_CPU_TICK = 1000 / CPU_HZ;
const MS_PER_TIMER_TICK = 1000 / TIMER_HZ;

async function run() {
    await init();

    emulator = new Chip8Emulator('canvas');

    setupKeyboard();
    setupUI();

    console.log("Ready! Load a ROM file to start.");
}

/* --------------------------------------------------------- */
/*                       KEYBOARD INPUT                      */
/* --------------------------------------------------------- */
function setupKeyboard() {
    document.addEventListener('keydown', (e) => {
        if (emulator) emulator.key_down(e.key);
    });

    document.addEventListener('keyup', (e) => {
        if (emulator) emulator.key_up(e.key);
    });
}

/* --------------------------------------------------------- */
/*                    UI (ROM, pause, reset)                 */
/* --------------------------------------------------------- */
function setupUI() {
    // ROM loader
    document.getElementById('romFile').addEventListener('change', async (e) => {
        const file = e.target.files[0];
        if (!file) return;

        const arrayBuffer = await file.arrayBuffer();
        romData = new Uint8Array(arrayBuffer); // <— store ROM

        loadRom();
    });

    // Pause
    document.getElementById('pauseBtn').addEventListener('click', togglePause);

    // Restart = reload current ROM
    document.getElementById('restartBtn').addEventListener('click', () => {
        if (!romData) {
            console.log("Load a ROM first.");
            return;
        }
        loadRom();
    });
}

/* --------------------------------------------------------- */
/*                     LOAD OR RELOAD ROM                    */
/* --------------------------------------------------------- */
function loadRom() {
    emulator = new Chip8Emulator('canvas');

    emulator.load_rom(romData);

    isPaused = false;
    document.getElementById('pauseBtn').textContent = 'Pause';

    // Start loop if not running
    if (!animationId) {
        gameLoop();
    }
}

/* --------------------------------------------------------- */
/*                     PAUSE / RESUME                        */
/* --------------------------------------------------------- */
function togglePause() {
    if (!romData) {
        console.log("Load a ROM first.");
        return;
    }

    isPaused = !isPaused;
    document.getElementById('pauseBtn').textContent = isPaused ? 'Resume' : 'Pause';

    if (!isPaused && !animationId) {
        gameLoop(); // resume animation
    }
}

/* --------------------------------------------------------- */
/*                         MAIN LOOP                          */
/* --------------------------------------------------------- */
function gameLoop(time = 0) {
    if (isPaused || !romData) {
        animationId = null;
        return;
    }

    // ---------------------------------------------------------
    // CPU: run at ~600 Hz
    // ---------------------------------------------------------
    accumulator += time - lastTime;
    lastTime = time;

    while (accumulator >= MS_PER_CPU_TICK) {
        emulator.tick();
        accumulator -= MS_PER_CPU_TICK;
    }

    // ---------------------------------------------------------
    // Timers: run **exactly** at 60 Hz
    // ---------------------------------------------------------
    if (time - lastTimerUpdate >= MS_PER_TIMER_TICK) {
        emulator.tick_timers();
        lastTimerUpdate += MS_PER_TIMER_TICK;
    }

    // ---------------------------------------------------------
    // Render at monitor refresh rate (vsync)
    // ---------------------------------------------------------
    emulator.render();

    animationId = requestAnimationFrame(gameLoop);
}

/* --------------------------------------------------------- */

run().catch(console.error);

