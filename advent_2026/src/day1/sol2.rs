use std::fs;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("./input2.txt")?;   

    let numbers: Vec<i32> = contents
        .lines()
        .map(|line| line.trim().parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()?;

    let mut mp: HashMap<i32, i32> = HashMap::new();
    
    for i in numbers {
        mp.entry(i).and_modify(|e| {*e += 1}).or_insert(1);
    }

    let mut bp = BinaryHeap::new();

    for (key, val) in mp {
        bp.push(Reverse((val, key)));
    }                                   

    let mut res: i64 = 1i64;

    for _ in 0..3 {
        let Reverse((val, key)) = bp.pop().unwrap();

        println!("{}: {}", key, val);

        res *=  key as i64;
    }

    println!("Result: {}", res);

    Ok(())
}
