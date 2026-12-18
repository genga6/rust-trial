use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

const PAGE_LEN: usize = 24;

fn main() {
    let files: Vec<String> = env::args().skip(1).collect();

    if files.is_empty() {
        do_more(io::stdin().lock());
    } else {
        for name in &files {
            match File::open(name) {
                Ok(file) => do_more(BufReader::new(file)),
                Err(err) => eprintln!("more-1: {name}: {err}"),
            }
        }
    }
}

fn do_more(input: impl BufRead) {
    let mut lines_left = PAGE_LEN;

    for line in input.lines() {
        let line = line.expect("読み込みに失敗しました");

        if lines_left == 0 {
            match see_more() {
                0 => return,
                n => lines_left = n,
            }
        }

        println!("{line}");
        lines_left -= 1;
    }
}

fn see_more() -> usize {
    print!("\x1b[7m--More--\x1b[0m");
    io::stdout().flush().unwrap();

    let mut answer = String::new();
    let n = io::stdin().read_line(&mut answer).unwrap();

    print!("            \r");
    io::stdout().flush().unwrap();

    if n == 0 {
        return 0;
    }

    match answer.chars().next() {
        Some('q') => 0,
        Some(' ') => PAGE_LEN,
        _ => 1,
    }
}
