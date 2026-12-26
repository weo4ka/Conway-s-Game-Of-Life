use std::{
    mem,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use crate::{grid::calculate_index_from_pos, render::Gui};

pub mod grid;
pub mod render;

pub enum Command {
    Pause,
    Resume,
    SetCell(usize, usize, bool),
    ChangeTickrate(u64),
    Clear,
    Step(usize),
}

pub struct Settings {
    grid_size: usize,
    default_tickrate_ms: u64,
    default_step_amount: usize,
    default_zoom: f32,
    background_color: egui::Color32,
    alive_cell_color: egui::Color32,
    grid_color: egui::Color32,
}

fn main() {
    let settings = Settings {
        grid_size: 512,
        default_tickrate_ms: 50,
        default_step_amount: 1,
        default_zoom: 12.5,
        background_color: egui::Color32::BLACK,
        alive_cell_color: egui::Color32::GOLD,
        grid_color: egui::Color32::DARK_GRAY,
    };

    let (sx, rx) = mpsc::channel::<Vec<bool>>();
    let (cmd_sx, cmd_rx) = mpsc::channel::<Command>();

    thread::spawn(move || {
        let mut grid: Vec<bool> = grid::create_empty_grid(settings.grid_size);
        let mut next_grid: Vec<bool> = grid::create_empty_grid(settings.grid_size);

        let mut paused = false;
        let mut tick = Duration::from_millis(settings.default_tickrate_ms);
        let mut next = Instant::now() + tick;

        loop {
            //Drain all pending commands
            loop {
                match cmd_rx.try_recv() {
                    Ok(Command::Pause) => paused = true,
                    Ok(Command::Resume) => paused = false,
                    Ok(Command::SetCell(x, y, state)) => {
                        grid[calculate_index_from_pos(x, y, settings.grid_size)] = state
                    }
                    Ok(Command::Clear) => {
                        for i in 0..grid.len() {
                            grid[i] = false;
                        }
                    }
                    Ok(Command::ChangeTickrate(tickrate)) => {
                        tick = Duration::from_millis(tickrate);
                    }
                    Ok(Command::Step(amount)) => {
                        if !paused {
                            continue;
                        }
                        for _ in 0..amount {
                            grid::tick(&grid, &mut next_grid, settings.grid_size);
                            mem::swap(&mut grid, &mut next_grid);
                            sx.send(grid.clone()).ok();
                        }
                    }
                    Err(_) => {
                        break;
                    }
                }
            }

            if !paused {
                grid::tick(&grid, &mut next_grid, settings.grid_size);
                //Cleanly swap allocated heap between old buf (grid) and new buf (next_grid)
                mem::swap(&mut grid, &mut next_grid);
            }

            let now = Instant::now();
            if now < next {
                thread::sleep(next - now);
            }

            if let Err(e) = sx.send(grid.clone()) {
                eprintln!("Error while sending snapshot! {e}")
            }
            next += tick;
        }
    });

    if let Err(e) = eframe::run_native(
        "Conway's Game of Life",
        eframe::NativeOptions::default(),
        Box::new(move |_cc| {
            Ok(Box::new(Gui::create_gui(
                rx,
                cmd_sx,
                settings.grid_size,
                settings,
            )))
        }),
    ) {
        eprintln!("Error while running window! {e}")
    }
}
