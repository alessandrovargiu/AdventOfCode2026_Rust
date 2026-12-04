/**
 *
 *  AOC - day3
 *  Input:  map with squares (corners drawed with '#')
 *  Goal:   find number of subsquares (classic algorithm problem)
 *  Output: number of total squares (plain and tilted ones together)
 *
 *  Strategy:
 *      Recursive approach (rust discourages this, but I wanted to try)
 *        Every time I find a corner '#', I start looking for the other ones to find the square.
 *        with a parameter called k that tells the size of the square to find
 *        The recursion is called doing k + 1 to repeat the search from the same point
 *        but for a bigger square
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

fn find_square_rot(g: &Grid, k: usize, r: usize, c: usize, h: usize, w: usize, rot: usize) -> i32 {

    /* Out of matrix bounds */
    if r + k >= h || c + k - rot >= w || rot > c {
        return 0;
    }

    let mut found = 0;
    /* Check TOP-RIGHT, then BOTTOM-LEFT, then BOTTOM-RIGHT */
    if g[r + rot][c + k - rot] == '#' 
        && g[r + k - rot][c - rot] == '#' 
        && g[r + k][c + k - 2 * rot] == '#' 
    {
        found += 1;
    }
    
    return found + find_square_rot(g, k + 1, r, c, h, w, rot);
}

fn find_square(g: &Grid, k: usize, r: usize, c: usize, h: usize, w: usize, rot: usize) -> i32 {
    
    /* Out of matrix bounds */
    if r + k >= h || c + k >= w {
        return 0;
    }

    let mut found = 0;
    /* Check TOP-RIGHT, then BOTTOM-LEFT, then BOTTOM-RIGHT */
    if g[r][c + k] == '#' && g[r + k][c] == '#' && g[r + k][c + k] == '#' {
        found = 1;
    }
    
    return found + find_square(g, k + 1, r, c, h, w, rot);       /* Try bigger square */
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
    let mut rot = 0;
    for r in 0..h-1 {
        for c in 0..w-1 {
            if grid[r][c] == '#' {
                count += find_square(&grid, 1, r, c, h, w, rot);
            } 
        }
    }
    println!("Number of squares: {count}");
    
    for r in 0..h-1 {
        for c in 0..w-1 {
                if grid[r][c] == '#' {
                    for rot in 1..=c {
                        count += find_square_rot(&grid, rot+1, r, c, h, w, rot);
                    }
                }
            }
        }
    println!("Number of squares (with tilted ones): {count}");

    /**
     *  END OF CORE PROGRAM
     */
    println!("Time elapsed {:.2?}", t.elapsed());
}
