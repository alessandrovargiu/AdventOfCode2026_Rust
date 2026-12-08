/**
 *
 *  AOC - day4
 *  Input:  list of barcodes
 *  Goal:   find fewest number of instructions required to reprint each barcode
 *  Output: Total number of required instructions (minimized) + instruction required
 *      for giant barcode
 *
 */

use std::fs;
use std::time::Instant;

fn main() {
    
    let t = Instant::now();
    /**
     *  CORE PROGRAM
     */
    let input = fs::read_to_string("barcodes.txt")
        .expect("Error during file read");
    let list_len = input.len();

    let mut barcodes_list: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();
    let input_len = barcodes_list.len();
    
    /* Part 2 - Reuse the algorithm
     *   append giantBarcode at the end of the list */
    let giantBarcodeStr : String = input.lines().collect();
    barcodes_list.push(giantBarcodeStr.as_bytes().to_vec());

    /* Starting from min length k (pruning), test all patterns. If they all 
     * fail for that length, go to next one */
    let mut tot_num_instr = 0;
    let mut tot_num_giantInstr = 0;
    let barlist_len = barcodes_list.len();
    let mut idx = 0;
    for barcode in &barcodes_list {
        let barcode_len = barcode.len();
        idx += 1;

        /* Find minimum length required by barcode */
        let mut distinct_chars: Vec<u8> = Vec::new();
        for &ch in barcode {
            if ch != b'?' {
                if !distinct_chars.contains(&ch) {
                    distinct_chars.push(ch);
                }
            }
        }
        // So that all '?' string doesn't start at zero
        let min_len = distinct_chars.len().max(1);

        for k in min_len..=barcode_len {
            let mut pat = vec![b'?'; k];
            let mut ok = true;

            for j in 0..barcode_len {
                
                let mut ch = barcode[j];
                if ch == b'?'{
                    continue;                   // go to next character
                }
                
                let slot = j % k;
                if pat[slot] == b'?' {
                    pat[slot] = ch;
                } else if pat[slot] != ch {
                    ok = false;                 // found conflict with this sequence
                    break;
                }
            }

            if ok == true {
                if idx == barlist_len {
                    tot_num_giantInstr = k;
                }
                else {
                    tot_num_instr += k;
                    break;

                }
                break;
            }
        }
    }
    println!("Total number of instructions: {}", tot_num_instr);
    println!("Required instructions for giant barcode {}", tot_num_giantInstr);
    
    /**
     *  END OF CORE PROGRAM
     */
    println!("Time elapsed {:.2?}", t.elapsed());
}
