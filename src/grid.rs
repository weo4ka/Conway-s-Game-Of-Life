pub fn tick(grid: &[bool], next: &mut [bool], size: usize) {
    //Iterate through the whole grid
    for x in 0..size {
        for y in 0..size {
            //Calculate cell's index from position
            let idx = calculate_index_from_pos(x, y, size);

            //Counter to store, how many alive neighbours
            let mut cnt = 0;

            //'as u8' converts bool to 0 or 1, so that counter works

            //Check down, down-left, down-right
            if y > 0 {
                //down-left
                if x > 0 {
                    cnt += grid[idx - size - 1] as u8;
                }
                //down
                cnt += grid[idx - size] as u8;
                //down-right
                if x + 1 < size {
                    cnt += grid[idx - size + 1] as u8;
                }
            }

            //Check left
            if x > 0 {
                cnt += grid[idx - 1] as u8;
            }
            //Check right
            if x + 1 < size {
                cnt += grid[idx + 1] as u8;
            }
            //Check up, up-right, up-left
            if y + 1 < size {
                //up-left
                if x > 0 {
                    cnt += grid[idx + size - 1] as u8;
                }
                //up
                cnt += grid[idx + size] as u8;
                //up-right
                if x + 1 < size {
                    cnt += grid[idx + size + 1] as u8;
                }
            }

            //Set cell in next tick buffer
            next[idx] = cnt == 3 || (cnt == 2 && grid[idx])
        }
    }
}

pub fn create_empty_grid(size: usize) -> Vec<bool> {
    //Create new grid and give it fully to the caller, because we do not need it here anymore
    vec![false; size * size]
}

pub fn calculate_index_from_pos(x: usize, y: usize, size: usize) -> usize {
    x + (size * y)
}
