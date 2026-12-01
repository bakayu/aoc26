use std::{
    collections::HashMap,
    env,
    io::{self, BufRead},
};

#[derive(Clone, Copy, Debug)]
struct Entry {
    id: u32,
    freq: u32,
}

fn main() {
    println!("day 1");
    let find_max = env::args().nth(1).as_deref() != Some("min");

    let mut freq_map: HashMap<u32, u32> = HashMap::new();

    let default_value = if find_max { 0 } else { u32::MAX };
    let (mut entry1, mut entry2, mut entry3) = (
        Entry {
            id: 0,
            freq: default_value,
        },
        Entry {
            id: 0,
            freq: default_value,
        },
        Entry {
            id: 0,
            freq: default_value,
        },
    );

    for line in io::stdin().lock().lines() {
        let line = line.expect("Failed to read line");
        let val = line.trim();

        if val.is_empty() {
            break;
        }

        let id: u32 = val.parse().expect("not valid number");
        *freq_map.entry(id).or_default() += 1;
    }

    for (id, freq) in freq_map {
        update_best_ids(&mut entry1, &mut entry2, &mut entry3, id, freq, find_max);
    }

    println!("1: {:?}\n2: {:?}\n3: {:?}", entry1, entry2, entry3);
    println!("soln: {}", entry1.id * entry2.id * entry3.id);
}

fn update_best_ids(
    entry1: &mut Entry,
    entry2: &mut Entry,
    entry3: &mut Entry,
    id: u32,
    freq: u32,
    find_max: bool,
) {
    let should_swap = |a, b| {
        if find_max { a >= b } else { a <= b }
    };

    if should_swap(freq, entry1.freq) {
        *entry3 = *entry2;
        *entry2 = *entry1;
        *entry1 = Entry { id, freq };
    } else if should_swap(freq, entry2.freq) {
        *entry3 = *entry2;
        *entry2 = Entry { id, freq };
    } else if should_swap(freq, entry3.freq) {
        *entry3 = Entry { id, freq }
    }
}
