use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use crate::{
    grid::{Cell, CellState},
    render::Gui,
};

pub mod grid;
pub mod render;

pub enum Command {
    Pause,
    Resume,
    SetCell(usize, usize, CellState),
    ChangeTickrate(u64),
    Clear,
}

fn main() {
    let (sx, rx) = mpsc::channel::<Vec<Cell>>();
    let (cmd_sx, cmd_rx) = mpsc::channel::<Command>();

    thread::spawn(move || {
        let mut grid: Vec<Cell> = Vec::new();
        let mut paused = false;

        grid::create_grid(&mut grid, 128);
        let mut tick = Duration::from_millis(10);
        let mut next = Instant::now() + tick;

        loop {
            //Drain all pending commands
            loop {
                match cmd_rx.try_recv() {
                    Ok(Command::Pause) => paused = true,
                    Ok(Command::Resume) => paused = false,
                    Ok(Command::SetCell(x, y, state)) => {
                        if let Some(c) =
                            grid.get_mut(grid::calculate_index_from_pos(x, y, 128) as usize)
                        {
                            c.state = state
                        }
                    }
                    Ok(Command::Clear) => {
                        for i in 0..grid.len() {
                            let c: &mut Cell = grid.get_mut(i).unwrap();
                            c.state = CellState::Dead
                        }
                    }
                    Ok(Command::ChangeTickrate(tickrate)) => {
                        tick = Duration::from_millis(tickrate);
                    }
                    Err(_) => {
                        break;
                    }
                }
            }

            if !paused {
                grid::tick(&mut grid, 128);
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
        Box::new(move |_cc| Ok(Box::new(Gui::create_gui(rx, cmd_sx, 128, 10)))),
    ) {
        eprintln!("Error while running window! {e}")
    }
}
