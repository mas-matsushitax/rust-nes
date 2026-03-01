#![allow(unused)]

use rand::Rng;
use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::{Color, PixelFormatEnum};

use crate::bus::Bus;
use crate::cpu::CPU;
use crate::rom::utils::create_rom_from_file;
use crate::traits::Mem;

const CPU_STEPS_PER_CALLBACK: usize = 3;

pub fn run() {
    // init sdl2
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let window = video_subsystem
        .window("Snake game (iNES)", (32.0 * 10.0) as u32, (32.0 * 10.0) as u32)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window
        .into_canvas()
        .accelerated()
        .present_vsync()
        .build()
        .unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();
    canvas.set_scale(10.0, 10.0).unwrap();
    let creator = canvas.texture_creator();
    let mut texture = creator
        .create_texture_streaming(PixelFormatEnum::RGB24, 32, 32)
        .unwrap();

    // init cpu & load rom
    let rom = create_rom_from_file(snake_rom_path())
        .unwrap_or_else(|err| panic!("failed to load ROM: {}", err));
    let mut cpu = CPU::new(Bus::new(rom));
    cpu.ignore_brk = true;
    cpu.reset();

    let mut color_state = [0u8; 32 * 32];
    let mut screen_state = [0u8; 32 * 3 * 32];
    let mut rng = rand::thread_rng();
    let mut callback_step_counter = 0usize;

    cpu.run_with_callback(move |cpu| {
        callback_step_counter += 1;
        if callback_step_counter < CPU_STEPS_PER_CALLBACK {
            return;
        }
        callback_step_counter = 0;

        handle_user_input(cpu, &mut event_pump);

        cpu.mem_write(0xFE, rng.gen_range(1, 16));

        if read_screen_state(cpu, &mut color_state, &mut screen_state) {
            texture.update(None, &screen_state, 32 * 3).unwrap();
            canvas.copy(&texture, None, None).unwrap();
            canvas.present();
        } else {
            std::thread::sleep(std::time::Duration::new(0, 70));
        }
    });
}

fn snake_rom_path() -> String {
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("ines_files");
    path.push("snake.nes");
    path.to_string_lossy().to_string()
}

fn handle_user_input(cpu: &mut CPU, event_pump: &mut EventPump) {
    for event in event_pump.poll_iter() {
        match event {
            Event::Quit { .. }
            | Event::KeyDown {
                keycode: Some(Keycode::Escape),
                ..
            } => std::process::exit(0),
            Event::KeyDown {
                keycode: Some(Keycode::W),
                ..
            } => {
                cpu.mem_write(0xFF, 0x77);
            }
            Event::KeyDown {
                keycode: Some(Keycode::S),
                ..
            } => {
                cpu.mem_write(0xFF, 0x73);
            }
            Event::KeyDown {
                keycode: Some(Keycode::A),
                ..
            } => {
                cpu.mem_write(0xFF, 0x61);
            }
            Event::KeyDown {
                keycode: Some(Keycode::D),
                ..
            } => {
                cpu.mem_write(0xFF, 0x64);
            }
            _ => {}
        }
    }
}

fn color(byte: u8) -> Color {
    match byte {
        0 => Color::BLACK,
        1 => Color::WHITE,
        2 | 9 => Color::GREY,
        3 | 10 => Color::RED,
        4 | 11 => Color::GREEN,
        5 | 12 => Color::BLUE,
        6 | 13 => Color::MAGENTA,
        7 | 14 => Color::YELLOW,
        _ => Color::CYAN,
    }
}

fn read_screen_state(cpu: &mut CPU, color_state: &mut [u8; 32 * 32], frame: &mut [u8; 32 * 3 * 32]) -> bool {
    let mut update = false;
    for (idx, addr) in (0x200u16..0x600u16).enumerate() {
        let color_idx = cpu.mem_read(addr);
        if color_state[idx] == color_idx {
            continue;
        }

        color_state[idx] = color_idx;
        let frame_idx = idx * 3;
        let (b1, b2, b3) = color(color_idx).rgb();
        frame[frame_idx] = b1;
        frame[frame_idx + 1] = b2;
        frame[frame_idx + 2] = b3;
        update = true;
    }
    update
}

