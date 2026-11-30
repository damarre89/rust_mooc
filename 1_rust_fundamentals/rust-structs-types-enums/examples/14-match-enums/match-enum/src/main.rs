use std::env;
enum FileSize {
    Bytes(u64),
    Kilobytes(f64),
    Megabytes(f64),
    Gigabytes(f64),
}

fn format_size(size: u64) -> String {
    let filesize = match size {
        0..=999 => FileSize::Bytes(size),
        1000..=999_999 => FileSize::Kilobytes(size as f64 / 1000.0),
        1_000_000..=999_999_999 => FileSize::Megabytes(size as f64 / 1_000_000.0),
        _ => FileSize::Gigabytes(size as f64 / 1_000_000_000.0),
    };

    match filesize {
        FileSize::Bytes(bytes) => format!("{} bytes", bytes),
        FileSize::Kilobytes(kb) => format!("{:.2} KB", kb),
        FileSize::Megabytes(mb) => format!("{:.2} MB", mb),
        FileSize::Gigabytes(gb) => format!("{:.2} GB", gb),
    }
}


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Please provide a size in bytes as an argument.");
        return;
    }
    let s_size_input = &args[1];
    println!("Entered size is: {}.", s_size_input);
    // remove last two characters of the string, store in a new variable
    let s_size_nr = &s_size_input[..s_size_input.len() - 2];
    println!("Size without last two characters is: {}.", s_size_nr);
    // get last two characters of the string
    let last_two_chars = &s_size_input[s_size_input.len() - 2..];
    println!("Last two characters are: {}.", last_two_chars);
    // convert the string to a number
    let size: u64 = match s_size_nr.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please provide a valid number.");
            return;
        }
    };
    println!("Size as number is: {}.", size);
    // multiply size by 1000 if last two characters are "KB", by 1_000_000 if last two characters are "MB", and by 1_000_000_000 if last two characters are "GB"
    let total_size = match last_two_chars {
        "KB" => size * 1000,
        "MB" => size * 1_000_000,
        "GB" => size * 1_000_000_000,
        _ => size,
    };
    println!("{}", total_size);
    let result = format_size(total_size);
    println!("{}", result)
}
