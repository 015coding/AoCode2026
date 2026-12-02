use std::collections::HashMap;
use std::io::{self, Read};

fn main() {
    let mut buff = String::new();
    io::stdin().read_to_string(&mut buff).unwrap();

    let mut map : HashMap<String, i32> = HashMap::new();

    let mut lines = buff.lines();

    let first = lines.next().unwrap();

    map.insert(first.to_string(), 0);

    for line in lines {
        let num = line.to_string();
        *map.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(String , i32)> = map.into_iter().collect();

    pairs.sort_by(|a,b| b.1.cmp(&a.1));
    let mut ans = 1 ;

    for (key,v) in pairs.iter().take(3) {
        let a:i32 = key.trim().parse().unwrap();
        println!("{} {}", key , v);
        ans = ans * a;
    }
    println!("{}" , ans);
}
