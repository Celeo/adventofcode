use itertools::Itertools;
use log::info;

pub fn run(text: &str) {
    let res = text
        .split_terminator('\n')
        .counts()
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .fold(1u32, |total, (str, _)| total * str.parse::<u32>().unwrap());
    info!("{res}");
}
