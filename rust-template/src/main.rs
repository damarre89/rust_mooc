use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    println!("Hello, world!");
    let args: Vec<String> = env::args().collect();

    // The first argument is the path that was used to call the program.
    println!("My path is {}.", args[0]);
    let pathfile: &&String = &&args[1];
    println!("My file to parse is {}.", pathfile);

    let file = File::open(&pathfile);
    match file {
        Ok(file) => {
            let reader = BufReader::new(file);
            for line in reader.lines() {
                println!("{}",line.unwrap());
            }
        }
        Err(error) => match error.kind() {
            std::io::ErrorKind::NotFound => {
                println!("File not found: {}", error)
            }
            _ => {
                println!("Error opening file: {}", error)
            }
        },
    };
}
