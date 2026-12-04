/**
 *
 *  AOC - day3
 *  Input: 
 *  Goal:
 *  Output:
 *
 *  Strategy:
 *
 */

use std::fs::File;
use std::time::Instant;
use std::io::{self, BufRead};
use std::path::Path;

/* Output wrapped in a result to allow matching on errors 
 * Returns an iterator to the Reader of the lines of the file 
 */
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

// Typedef
type Grid = Vec<Vec<char>>;

/* Utility function: print Grid (vec<vec<char>>)*/
fn show(g: &Grid) {
    for row in g {
        println!("{}", row.iter().collect::<String>());
    }
}
/*
fn find_square_rot(g: &Grid, k: usize, r: usize, c: usize, h: usize, w: usize, rot: usize) -> i32 {

    return found + find_square(g, k + 1, r, c, h, w);       /* Try bigger square */

}
*/
/* 
if g[r + rot][c + k] == '#' && g[r + k - rot][c - rot] == '#' && g[r + k][c + k - rot] == '#' {
            return 1;
        }
*/

fn find_square(g: &Grid, k: usize, r: usize, c: usize, h: usize, w: usize) -> i32 {
    
    /* Out of matrix bounds */
    if r + k >= h || c + k >= w {
        return 0;
    }

    let mut found = 0;
    /* Check TOP-RIGHT, then BOTTOM-LEFT, then BOTTOM-RIGHT */
    if g[r][c + k] == '#' && g[r + k][c] == '#' && g[r + k][c + k] == '#' {
        found = 1;
    }

    return found + find_square(g, k + 1, r, c, h, w);       /* Try bigger square */
}

fn main() {
    
    let t = Instant::now();
    /**
     *  CORE PROGRAM
     */

    // Map Matrix
    let mut grid: Grid = Vec::new();
    /* Read input line by line */
    if let Ok(lines) = read_lines("./map.txt") {
        /* Consumes iterator, returns an (optional) String */
        for line in lines.map_while(Result::ok) {
            grid.push(line.chars().collect());
        }
    }
    let (h, w) = (grid.len(), grid[0].len());


    let mut count = 0;
    for r in 0..h-1 {
        for c in 0..w-1 {
            if grid[r][c] == '#' {
                count += find_square(&grid, 1, r, c, h, w);
            }
        }
    }
    println!("Number of squares: {count}");

    /**
     *  END OF CORE PROGRAM
     */
    println!("Time elapsed {:.2?}", t.elapsed());
}
