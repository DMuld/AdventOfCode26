use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::vec;

pub fn run() {
    println!("DayTwo");
    // NOTE: Read from a file in rust

    let file = File::open("./src/inputs/day_two.txt").unwrap();

    let reader = BufReader::new(file);

    let mut input: Vec<char> = Vec::new();
    for line in reader.lines() {
        input = line.unwrap().chars().collect();
    }

    let p1_answer = count_steps(&input);
    println!("P1 Answer: {:?}", p1_answer);

    let mut new_vec: Vec<char> = Vec::new();

    let mut hmap: HashMap<char, usize> = HashMap::new();
    for v in &input {
        match hmap.get_mut(v) {
            Some(inc) => *inc += 1,
            None => {
                hmap.insert(v.to_owned(), 1);
            }
        }
    }

    new_vec.append(&mut vec!['r'; hmap[&'r']]);
    new_vec.append(&mut vec!['v'; hmap[&'v']]);
    new_vec.append(&mut vec!['b'; hmap[&'b']]);
    new_vec.append(&mut vec!['g'; hmap[&'g']]);
    // new_vec.append(&mut vec!['y'; hmap[&'y']]);
    new_vec.append(&mut vec!['o'; hmap[&'o']]);

    let p2_answer = count_steps(&new_vec);
    println!("P2 Answer: {:?}", p2_answer);
}

fn count_steps(input: &Vec<char>) -> i32 {
    let ordering = vec!['o', 'y', 'g', 'b', 'v', 'r'];
    let mut o_ctr = 0;
    let mut i_ctr = 0;
    let mut count = 0;

    loop {
        if input.len() == i_ctr {
            break;
        }
        if ordering[o_ctr] == input[i_ctr] {
            i_ctr += 1;
        }
        if o_ctr == 5 {
            o_ctr = 0;
        } else {
            o_ctr += 1
        }
        count += 1;
    }
    count
}
