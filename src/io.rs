use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};

pub fn read_save(path: &Path, grid: &mut Vec<u8>) -> std::io::Result<()> {
    let contents: Vec<u8> = fs::read(path)?;
    for i in 0..grid.len() {
        grid[i] = contents[i];
    }

    Ok(())
}

pub fn write_save(grid: &Vec<u8>, path: &Path) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(&grid)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid;
    use std::fs;

    #[test]
    fn write_save_test() -> std::io::Result<()> {
        let mut grid: Vec<u8> = grid::create_empty_grid(8);

        grid::randomize(&mut grid, 8);
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("save.dat");

        write_save(&grid, path.as_path())?;

        Ok(())
    }

    #[test]
    fn read_save_test() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("save.dat");

        fs::write(&path, "\0\0\0\u{1}")?;
        let mut grid = grid::create_empty_grid(2);

        read_save(&path, &mut grid)?;

        assert_eq!(grid, [0, 0, 0, 1]);

        Ok(())
    }
}
