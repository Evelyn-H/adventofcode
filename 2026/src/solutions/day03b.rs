pub fn solve(input: &str) -> String {
    // map the input to a 2d array of bools for ease of use
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    let rows = grid.len().cast_signed();
    let cols = grid[0].len().cast_signed();

    // lil helper to read the grid with permissive bounds
    // just always returns false if we try to read outside the grid
    // updated from part one to also take negative numbers
    let cell = |x: isize, y: isize| {
        if x < 0 || y < 0 {
            false
        } else {
            *grid
                // as usize conversions are safe cause we already checked for <0
                .get(y.cast_unsigned())
                .and_then(|row| row.get(x.cast_unsigned()))
                .unwrap_or(&false)
        }
    };
    // tho if we're ever reading outside the grid that also means we're doing too much work
    // because we already know there can never be a tree there
    // so there's probably optimisations to be had in the algorithm wherever we read out of bounds

    // this time let's factor out the code to check if there's a square for a given top left corner
    // so we can parametrise it to check for rotations as well
    // cause the rotations are essentially just an offset that moves each corner the same distance but in a different direction
    // passing in an offset of zero is equivalent to the part 1 check
    let check = |left, y, offset: isize| {
        let mut total = 0;
        // find the other trees on this row to the right of it
        for right in (left + 1)..cols {
            // as i describe the direction of the offset, assume positive numbers, ofc for negative these are all swapped
            // the top right cell is offset downwards
            if cell(right, y + offset) {
                // and we found a second tree in the "same" row
                // d is calculated as just the horizontal distance between the left and right trees
                // we're not taking the offset into account, so in practice the square may be much larger
                // since we're essentially transforming the grid aligned square into a rotated square by spiraling the corners out
                let d: isize = right - left; // should always be positive by construction
                let below = y + d;
                // bottom left cell is offset leftwards
                // and bottom right cell is offset leftwards and downwards
                if cell(left - offset, below) && cell(right - offset, below + offset) {
                    // found two trees at the other corners, so we found a square!
                    // println!(
                    //     "square at rows ({}, {}), ({}, {}), ({}, {}), ({}, {}) [d={}, offset={}]",
                    //     left,
                    //     y,
                    //     right,
                    //     y + offset,
                    //     left - offset,
                    //     below,
                    //     right - offset,
                    //     below + offset,
                    //     d,
                    //     offset
                    // );
                    total += 1;
                }
            }
        }
        total
    };

    let mut total = 0;

    for y in 0..rows {
        // for each row we want to find all pairs of trees,
        // and then check the cells d rows down in those same cols,
        // where d is the horizontal distance between the two trees.
        for left in 0..cols {
            if cell(left, y) {
                // we found a tree!
                // check if we find a full square with this tree as the top left corner
                for offset in 0..=rows {
                    total += check(left, y, offset);
                }
            }
        }
    }

    total.to_string()
}
