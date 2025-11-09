use clap::{Parser, Subcommand};

pub mod day01;

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Day01,
}

fn main() {
    let  cli = Cli::parse();

    match cli.command {
        Commands::Day01 => day01::day01::run(),
    }
}

pub mod input {
    use std::{env, fs, process};

    pub fn get_input_lines(day: String) -> String {
        let file: String = match env::var("USE_EXAMPLE") {
            Ok(s) if file_exists(path(&s).as_str()) => path(&s),
            Ok(_) => String::from(format!("input/{}.example.txt", day)),
            Err(_) => String::from(format!("input/{}.txt", day)),
        };

        println!("Using {}", file);
        let input = match fs::read_to_string(file.clone()) {
            Ok(s) => s,
            Err(_) => {
                println!("unable to find file {}", file);
                process::exit(1);
            }
        };
        
        return input;
    }

    fn path(file: &str) -> String {
        "src/".to_owned() + file + ".txt"
    }

    fn file_exists(file: &str) -> bool {
        fs::metadata(file).is_ok()
    }

    pub fn lap(name: String, started_at: std::time::Instant) {
        println!("{} => {}ms", name, started_at.elapsed().as_millis());
    }
}
