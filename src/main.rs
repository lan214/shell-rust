#[allow(unused_imports)]
use std::io::{self, Write};
use std::collections::HashSet;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();

        let splits = line.trim()
            .split_whitespace()
            .collect::<Vec<&str>>();

        let command = splits[0];

        let known_command = HashSet::from(["exit", "echo", "type"]);

        match command {
            "exit" => break,
            "echo" => println!("{}", splits[1..].join(" ")),
            "type" => {
                let arg = splits[1..].join(" ");
                if known_command.contains(arg.as_str()) {
                    println!("{arg} is a shell builtin")
                } else {
                    println!("{arg} not found");
                }
            }
            _ => println!("{command}: command not found"),
        }
    }
}
