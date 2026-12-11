/**
 *
 *  AOC - day5
 *  Input:  list of buttons of the fancy microwave
 *  Goal:   Find sum of every number reachable in at most three button presses
 *
 *  Strategy: Triple for loop that iterates on each button combination
 *  and tests the result. A Null (no-op) button is added to the list so that
 *  "at most three" presses can be handled as exactly three.
 *
 */

use std::fs;
use std::time::Instant;

#[derive(Clone)]
enum ButtonType { Null, Append, Replace, Mul, Div, Octal, Bksp }

#[derive(Clone)]
struct Button {
    button_type: ButtonType,
    digit_a: u128,
    digit_b: u128,
}

/* Replace every digit A with digit B
 *  Note: when B is 0 and the leading digit is replaced, the zero disappears
 * */
fn replace(displayed: u128, a: u128, b: u128) -> u128
{
    let mut d : Vec<u8> = displayed.to_string().into_bytes();

    for digit in d.iter_mut() {
        if *digit == b'0' + a as u8 {
            *digit = b'0' + b as u8;
        }
    }

    return std::str::from_utf8(&d).unwrap().parse().unwrap();     // "09" -> 9, "00" -> 0
}

/* Append digit. If display is 0, "0N" parses back to N, so the 0 is replaced */
fn append(displayed: u128, digit: u128) -> u128
{
    let mut d : Vec<u8> = displayed.to_string().into_bytes();
    d.push(b'0' + digit as u8);                                         // append new value
    return std::str::from_utf8(&d).unwrap().parse().unwrap();           // back to number
}

fn octal(displayed: u128) -> u128
{
    return format!("{:o}", displayed).parse().unwrap();
}

/* Remove right most digit. A single digit becomes 0 */
fn bksp(displayed: u128) -> u128
{
    return displayed / 10;
}

fn press_button (b: &Button, displayed: u128, max_value: u128) -> u128
{
    let res = match b.button_type {
        ButtonType::Null    => displayed,
        ButtonType::Append  => append(displayed, b.digit_a),
        ButtonType::Replace => replace(displayed, b.digit_a, b.digit_b),
        ButtonType::Mul     => displayed * b.digit_a,
        ButtonType::Div     => displayed / b.digit_a,
        ButtonType::Octal   => octal(displayed),
        ButtonType::Bksp    => bksp(displayed),
    };

    if max_value != 0 && res > max_value {
        return displayed;
    }
    return res;
}

/* Press the buttons in order, each one acting on the result of the previous one */
fn compute_button_set(button_set: &[&Button], displayed: u128) -> u128
{
    let mut res = 0;
    for _b in button_set {
        res = press_button(_b, displayed, 0);
    }
    return res;
}

fn main() {

    let t = Instant::now();
    /*
     *  CORE PROGRAM
     */
    let input = fs::read_to_string("buttons.txt").unwrap();
    let mut buttons : Vec<Button> = Vec::new();
    let display = 0;                    // initial displayed digit is 0

    /* Fetch each button from input. but[0] is always '[' */
    for but_str in input.split_whitespace() {
        let mut b = Button { button_type: ButtonType::Null, digit_a: 0, digit_b: 0 };
        let but = but_str.as_bytes();

        if !but[1].is_ascii_digit() {
            match but[1] {
                c @ (b'/' | b'*') => {
                    b.button_type = if c == b'/' { ButtonType::Div } else { ButtonType::Mul };
                    /* Fetch number (can have more digits, e.g. [*11]) */
                    let mut idx = 2;
                    let mut digit = 0;
                    while idx < but.len() && but[idx].is_ascii_digit() {
                        digit = digit * 10 + (but[idx] - b'0') as u128;
                        idx += 1;
                    }
                    b.digit_a = digit;
                }
                b'o' => b.button_type = ButtonType::Octal,
                b'b' => b.button_type = ButtonType::Bksp,
                _    => println!("Error. Invalid button! {}", but_str),
            }
        } else {
            /* Append [A] or Replace [A->B] buttons */
            match but[2] {
                b']' => {
                    b.button_type = ButtonType::Append;
                    b.digit_a = (but[1] - b'0') as u128;
                }
                b'-' => {
                    b.button_type = ButtonType::Replace;
                    b.digit_a = (but[1] - b'0') as u128;
                    b.digit_b = (but[4] - b'0') as u128;
                }
                _    => println!("Error. Invalid button! {}", but_str),
            }
        }
        buttons.push(b);
    }

    /* No-op button: lets the triple loop also cover 0, 1 and 2 presses */
    buttons.push(Button { button_type: ButtonType::Null, digit_a: 0, digit_b: 0 });

    /* Now compute all possibilities */
    let mut nums : Vec<u128> = Vec::new();
    for b1 in &buttons {                            // same as buttons.iter()
        for b2 in &buttons {
            for b3 in &buttons {
                let button_set = [b1, b2, b3];
                let res = compute_button_set(&button_set, display);
                if !nums.contains(&res) {
                    nums.push(res);
                }
            }
        }
    }

    let sum : u128 = nums.iter().sum();
    println!("Reachable numbers: {}", nums.len());
    println!("Part 1: {}", sum);

    /* BFS the entire display (four digits max means 10000 nodes at most) */
    let max_value: u128 = 9999;
    let mut seen = vec![false; (max_value + 1) as usize];
    let mut queue : Vec<u128> = vec![display];
    seen[display as usize] = true;

    let mut idx = 0;
    while idx < queue.len() {
        let cur = queue[idx];
        idx += 1;
        for b in &buttons {
            let res = press_button(b, cur, max_value);
            if !seen[res as usize] {
                seen[res as usize] = true;
                queue.push(res);
            }
        }
    }

    let sum2: u128 = queue.iter().sum();
    println!("Sum of reachable numbers (part 2): {}", sum2);

    /*
     *  END OF CORE PROGRAM
     */
    println!("Elapsed time {:.2?}", t.elapsed());
}
