use std::env;
use std::error::Error;
use std::fs;
use std::process;

use minigrep::search;
use minigrep::search_case_insensitive;

fn main() {
    let mut args: Vec<String> = env::args().collect();

    let config = Config::build(&mut args).unwrap_or_else(|err| {
        eprintln!("Problem parsing args: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}")
    }

    Ok(())
}

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(args: &mut Vec<String>) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments")
        }

        let ignore_case;
        const INS_FLAG: &str = "--case-insensitive";

        if pop_flag(INS_FLAG, args) {
            ignore_case = true;
        } else {
            ignore_case = env::var("IGNORE_CASE").is_ok();
        }

        Ok(Config {
            query: args[1].clone(),
            file_path: args[2].clone(),
            ignore_case,
        })
    }
}

fn pop_flag(flag: &str, args: &mut Vec<String>) -> bool {
    if let Some(idx) = args.into_iter().position(|val| *val == flag) {
        args.remove(idx);
        return true;
    }
    false
}
