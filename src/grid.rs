use rand::RngExt;

pub fn tick(grid: &[u8], next: &mut [u8], size: usize) {
    //Iterate through the whole grid
    for x in 0..size {
        for y in 0..size {
            //Calculate cell's index from position
            let idx = calculate_index_from_pos(x, y, size);

            //Counter to store, how many alive neighbours
            let mut cnt = 0;

            //Check down, down-left, down-right
            if y > 0 {
                //down-left
                if x > 0 {
                    cnt += grid[idx - size - 1];
                }
                //down
                cnt += grid[idx - size];
                //down-right
                if x + 1 < size {
                    cnt += grid[idx - size + 1];
                }
            }

            //Check left
            if x > 0 {
                cnt += grid[idx - 1];
            }
            //Check right
            if x + 1 < size {
                cnt += grid[idx + 1];
            }
            //Check up, up-right, up-left
            if y + 1 < size {
                //up-left
                if x > 0 {
                    cnt += grid[idx + size - 1];
                }
                //up
                cnt += grid[idx + size];
                //up-right
                if x + 1 < size {
                    cnt += grid[idx + size + 1];
                }
            }

            //Set cell in next tick buffer
            next[idx] = if cnt == 3 || (cnt == 2 && grid[idx] == 1) {
                1
            } else {
                0
            }
        }
    }
}

pub fn randomize(next: &mut [u8], size: usize) {
    //Create rng instance
    let mut rng = rand::rng();

    //Iterate through the whole grid
    for x in 0..size {
        for y in 0..size {
            //Get cell value from its position
            let idx = calculate_index_from_pos(x, y, size);

            //Randomly change cell's value
            next[idx] = if rng.random_bool(0.65) { 1_u8 } else { 0_u8 };
        }
    }
}

pub fn create_empty_grid(size: usize) -> Vec<u8> {
    //Create new grid and give it fully to the caller, because we do not need it here anymore
    vec![0; size * size]
}

pub fn calculate_index_from_pos(x: usize, y: usize, size: usize) -> usize {
    x + (size * y)
}
