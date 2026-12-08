use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn run() {
    println!("DayOne");
    // NOTE: Read from a file in rust
    let file = File::open("./src/inputs/day_one.txt").unwrap();

    let reader = BufReader::new(file);

    let mut hmap: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let iline: i32 = line.unwrap().parse().unwrap();
        hmap.entry(iline).or_insert(1);
        match hmap.get_mut(&iline) {
            Some(inc) => *inc += 1,
            None => {
                hmap.insert(iline, 1);
            }
        }
    }

    // NOTE: Figure out the 3 most common
    let mut v: Vec<(i32, i32)> = hmap.iter().map(|(&k, &c)| (k, c)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.truncate(3);

    // NOTE: Figure out the 3 least common
    let mut v2: Vec<(i32, i32)> = hmap.iter().map(|(&k, &c)| (k, c)).collect();
    v2.sort_by(|a, b| a.1.cmp(&b.1));
    v2.truncate(3);

    // NOTE: Multiply them by 3
    println!("P1 Answer: {:?}", v[0].0 * v[1].0 * v[2].0);
    println!("P2 Answer: {:?}", v2[0].0 * v2[1].0 * v2[2].0);
}
