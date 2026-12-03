/**
 *  AOC - day2
 *  Input: Robot program with path to follow
 *  Goal:  Find distance dovered by following the path
 *  Output: Integer value of the distance
 *
 *  Strategy:
 *      1st part: simply loop on each letter of the program until you find all the matching
 *      waypoints
 *      2nd part: reorder path vector, generate new string with reordered path. Perform the main
 *      loop a second time with the new path, generate new total distance
 *      Probably not optimal but idc
 */

use std::fs;
use std::time::Instant;
use std::cmp::Reverse;

/* Conversion from char (waypoint) to distance value */
fn value(c: char) -> i32 {
        match c {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => 0,
        }
    }

fn main() {
    
    
    let t = Instant::now();

    /**
     *  CORE PROGRAM
     */

    /* Path: the list of checkpoints to reach during the road (waypoints) */
    let path = fs::read_to_string("path.txt")
        .expect("Error during file read");
    let path_len = path.len();
    
    /* Path_2: rearranged version (ex. from rybryb to rrbbyy, ordered by
     *  distance value */
    let mut nums: Vec<char> = path.chars().filter(|&c| c != '\n').collect();
    nums.sort_by_key(|&c| Reverse(value(c)));
    let path2: String = nums.into_iter().collect();

    /* Waypoints: the road to follow (infinite length of repeated string) */
    let wp = String::from("roygbv");
    let wp_len = wp.len();
    
    let mut wp_pos = 0;                  //modulo 6 (len of repeated waypoints string)
    let mut path_pos = 0;
    let mut total_distance = 0;
    
    while path_pos < path_len - 1 {
        wp_pos += 1;

        /* If matching waypoint found, advance to next path element */
        if path.as_bytes()[path_pos] == wp.as_bytes()[wp_pos % wp_len] {
            path_pos += 1;
        }
        
       total_distance += 1;
    }
    println!("Distance covered: {total_distance}");

    /* Repeat loop for second path */
    wp_pos = 0;
    path_pos = 0;
    total_distance = 0;
    while path_pos < path_len - 1 {
        wp_pos += 1;

        /* If matching waypoint found, advance to next path element */
        if path2.as_bytes()[path_pos] == wp.as_bytes()[wp_pos % wp_len] {
            path_pos += 1;
        }
        
       total_distance += 1;
    }   
    println!("New total distance: {total_distance}");
    
    /**
     *  END OF CORE PROGRAM
     */
    println!("Time elapsed: {:.2?}", t.elapsed());
}
