pub fn solve(input: &str) -> String {
    // map the input to a 2d array of bools for ease of use
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    // lil helper to read the grid with permissive bounds
    // just always returns false if we try to read outside the grid
    let cell = |x: usize, y: usize| *grid.get(y).and_then(|row| row.get(x)).unwrap_or(&false);
    // tho if we're ever reading outside the grid that also means we're doing too much work
    // because we already know there can never be a tree there
    // so there's probably optimisations to be had in the algorithm wherever we read out of bounds

    let mut total = 0;

    for y in 0..rows {
        // for each row we want to find all pairs of trees,
        // and then check the cells d rows down in those same cols,
        // where d is the horizontal distance between the two trees.
        for left in 0..cols {
            if cell(left, y) {
                // we found a tree!
                // now find the other trees on this row to the right of it
                for right in (left + 1)..cols {
                    if cell(right, y) {
                        // and we found a second tree in the same row
                        // so now check the coords below to see if we complete a square
                        let d: usize = right - left; // should always be positive by construction
                        let below = y + d;
                        if cell(left, below) && cell(right, below) {
                            // found two trees at the other corners, so we found a square!
                            // println!("square at rows {y}, {below} and cols {left}, {right}");
                            total += 1;
                        }
                    }
                }
            }
        }
    }

    total.to_string()
}
