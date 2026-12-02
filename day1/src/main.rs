/**
 *  AOC - day1
 *  Input: list of each container's ID number
 *  Goal: identify the three most common IDs in the list
 *  Output: multiplication of the three most common IDs
 *
 *  Strategy:
 *      use BTreeMap to order based on values (frequency of element in the list)
 *      extract ordered keys into vector and print most and less common
 */

use std::fs;
use std::collections::BTreeMap;
use std::time::Instant;

fn main() {
 
    /* Time measurement */
    let t = Instant::now();

    /**
     *  CORE PROGRAM
     */
    let file_in = fs::read_to_string("list.txt")
        .expect("Error during file read!");
    
    /* Collect input into vector */
    let nums: Vec<i32> = file_in
        .split_ascii_whitespace()
        .map(|x| x.parse().unwrap())            
        .collect();
    
    let mut m: BTreeMap<i32, usize> = BTreeMap::new();
    for x in nums {
        *m.entry(x).or_default() += 1;
    }
    
    /* Extract */
    let mut v: Vec<_> = m.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1));         // Order descending by value
    let ordered_keys: Vec<_> = v.into_iter().map(|(k, _)| k).collect();
    
    let len = ordered_keys.len();
    println!("Result (most common): {}", ordered_keys[0] * ordered_keys[1] * ordered_keys[2]);
    println!("Result (less common): {}", ordered_keys[len - 3] * ordered_keys[len - 2] * ordered_keys[len - 1]);

    /**
     *  END OF CORE PROGRAM
     */
    println!("Time elapsed: ({:.2?})", t.elapsed());
}
