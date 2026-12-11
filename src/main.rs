use std::ffi::OsString;
use std::process::ExitCode;

use rustcoin::encoding::generate_testnet_address;

const USAGE: &str = "Usage: rustcoin --generate-testnet-address\n       rustcoin --help";

#[derive(Debug, PartialEq, Eq)]
enum Command {
    GenerateTestnetAddress,
    Help,
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();

    match parse_args(&args) {
        Ok(Command::GenerateTestnetAddress) => generate_testnet_address(),
        Ok(Command::Help) => println!("{USAGE}"),
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn parse_args(args: &[OsString]) -> Result<Command, &'static str> {
    match args {
        [] => Ok(Command::Help),
        [flag] if flag == "--help" => Ok(Command::Help),
        [flag] if flag == "--generate-testnet-address" => Ok(Command::GenerateTestnetAddress),
        _ => Err("Expected --generate-testnet-address or --help, with no extra arguments."),
    }
}
