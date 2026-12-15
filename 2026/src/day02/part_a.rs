use log::info;

fn at(index: u32) -> char {
    match index % 6 {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => panic!(),
    }
}

fn next(index: u32, c: char) -> u32 {
    for delta in 1..7 {
        if at(index + delta) == c {
            return delta;
        }
    }
    panic!()
}

pub fn run(instructions: &str) {
    info!("{instructions}");
    let mut index = 0u32;
    for c in instructions.chars() {
        let delta = next(index, c);
        info!("index={index}, char={}, goto={c}, delta={delta}", at(index),);
        index += delta;
    }
    info!("Final index: {index}");
}
