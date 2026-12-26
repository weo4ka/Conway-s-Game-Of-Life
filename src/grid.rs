use rand::RngExt;
use strum::{EnumIter, IntoEnumIterator};

#[derive(Clone, Debug)]
pub struct Cell {
    pub x: usize,
    pub y: usize,
    pub state: CellState,
}

impl Cell {
    pub fn is_alive(&self) -> bool {
        match self.state {
            CellState::Dead => false,
            CellState::Alive => true,
        }
    }
}

//Will be used for coloring dying and born cells, when i implement substeps
#[derive(Clone, Debug)]
pub enum CellState {
    Dead,
    Alive,
}

#[derive(EnumIter)]
pub enum Direction {
    Up,
    Down,
    Right,
    Left,
    UpRight,
    UpLeft,
    DownRight,
    DownLeft,
}

impl Direction {
    pub fn delta(&self) -> (i16, i16) {
        match self {
            Direction::Up => (0, 1),
            Direction::Down => (0, -1),
            Direction::Right => (1, 0),
            Direction::Left => (-1, 0),
            Direction::UpRight => (1, 1),
            Direction::UpLeft => (-1, 1),
            Direction::DownRight => (1, -1),
            Direction::DownLeft => (-1, -1),
        }
    }
}

pub fn create_grid(grid: &mut Vec<Cell>, size: usize) {
    //Set the size of our grid and fill it with arbitrary Cells
    Vec::resize(
        grid,
        size * size,
        Cell {
            x: 0,
            y: 0,
            state: CellState::Dead,
        },
    );

    //let mut rng = rand::rng();
    //Iterate through our grid
    for x in 0..size {
        for y in 0..size {
            //Get cell's index in grid array
            let idx: usize = calculate_index_from_pos(x, y, size);

            //Safer and cleaner version, so we don't have to do borrowing shenanigans.
            grid[idx].x = x;
            grid[idx].y = y;

            //if rng.random_bool(0.4) {
            //    grid[idx].state = CellState::Alive
            //}
        }
    }
}

pub fn tick(grid: &mut Vec<Cell>, size: usize) {
    let mut next = grid.clone();

    for i in 0..grid.len() {
        let cell: &Cell = grid.get(i).unwrap();

        let mut alive_neighbours = 0;
        for dir in Direction::iter() {
            if check_neighbour(cell, &dir, grid, size) {
                alive_neighbours += 1;
            }
        }

        let alive = if cell.is_alive() {
            (2..=3).contains(&alive_neighbours)
        } else {
            alive_neighbours == 3
        };

        next[i].state = if alive {
            CellState::Alive
        } else {
            CellState::Dead
        };
    }

    *grid = next;
}

pub fn create_empty_grid(size: usize) -> Vec<Cell> {
    //Create new grid and give it fully to the caller, because we do not need it here anymore
    vec![
        Cell {
            x: 0,
            y: 0,
            state: CellState::Dead
        };
        size * size
    ]
}

pub fn check_neighbour(cell: &Cell, dir: &Direction, grid: &Vec<Cell>, size: usize) -> bool {
    let (dx, dy) = dir.delta();

    //Get safe coordinates, so that we don't get Index out of Bounds
    let x = clamp_coord(cell.x as i16 + dx, size as i16) as u16;
    let y = clamp_coord(cell.y as i16 + dy, size as i16) as u16;

    //Check if cell actually exists (it should but we check anyway cuz why not).
    //If exists, return if it dead or alive.
    match grid.get(calculate_index_from_pos(x as usize, y as usize, size) as usize) {
        None => false,
        Some(c) => c.is_alive(),
    }
}

fn clamp_coord(value: i16, size: i16) -> i16 {
    value.clamp(0, size - 1)
}

pub fn calculate_index_from_pos(x: usize, y: usize, size: usize) -> usize {
    x + (size * y)
}
