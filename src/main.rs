mod meminfo;
mod report;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use meminfo::read_meminfo;
use report::{build_report, format_report, PressureLevel, Thresholds};

const DEFAULT_MEMINFO: &str = "/proc/meminfo";

#[derive(Debug, PartialEq)]
struct Config {
    path: PathBuf,
    thresholds: Thresholds,
}

#[derive(Debug, PartialEq)]
enum Command {
    Run(Config),
    Help,
}

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(3)
        }
    }
}

fn run<I>(args: I) -> Result<ExitCode, String>
where
    I: IntoIterator<Item = String>,
{
    match parse_args(args)? {
        Command::Help => {
            print_help();
            Ok(ExitCode::SUCCESS)
        }
        Command::Run(config) => {
            let mem = read_meminfo(&config.path)
                .map_err(|error| format!("cannot read {}: {error}", config.path.display()))?;
            let report = build_report(&mem, config.thresholds);
            println!("{}", format_report(&report));
            let code: u8 = match report.level {
                PressureLevel::Ok => 0,
                PressureLevel::Warning => 1,
                PressureLevel::Critical => 2,
            };
            Ok(ExitCode::from(code))
        }
    }
}

fn parse_args<I>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = String>,
{
    let mut path = PathBuf::from(DEFAULT_MEMINFO);
    let mut warn = 90.0;
    let mut critical = 97.0;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--warn" => warn = next_percent(&mut iter, "--warn")?,
            "--critical" => critical = next_percent(&mut iter, "--critical")?,
            "--meminfo" => {
                let value = iter.next().ok_or("--meminfo needs a path")?;
                path = PathBuf::from(value);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    if warn >= critical {
        return Err("--warn must be lower than --critical".to_string());
    }

    Ok(Command::Run(Config {
        path,
        thresholds: Thresholds {
            warn_percent: warn,
            critical_percent: critical,
        },
    }))
}

fn next_percent<I>(iter: &mut I, flag: &str) -> Result<f64, String>
where
    I: Iterator<Item = String>,
{
    let raw = iter.next().ok_or_else(|| format!("{flag} needs a number"))?;
    let value = raw
        .parse::<f64>()
        .map_err(|_| format!("{flag} must be a number"))?;
    if !(0.0..=100.0).contains(&value) {
        return Err(format!("{flag} must be between 0 and 100"));
    }
    Ok(value)
}

fn print_help() {
    println!(
        "meminfo {}\n\nUSAGE:\n    meminfo [OPTIONS]\n\nOPTIONS:\n    --warn <percent>       warning threshold [default: 90]\n    --critical <percent>   critical threshold [default: 97]\n    --meminfo <path>       meminfo file [default: /proc/meminfo]\n    -h, --help             print help",
        env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defaults() {
        let command = parse_args(Vec::<String>::new()).unwrap();
        assert_eq!(
            command,
            Command::Run(Config {
                path: PathBuf::from(DEFAULT_MEMINFO),
                thresholds: Thresholds::default(),
            })
        );
    }

    #[test]
    fn parses_thresholds() {
        let command = parse_args(["--warn", "80", "--critical", "95"].map(String::from)).unwrap();
        match command {
            Command::Run(config) => {
                assert_eq!(config.thresholds.warn_percent, 80.0);
                assert_eq!(config.thresholds.critical_percent, 95.0);
            }
            Command::Help => panic!("expected run command"),
        }
    }

    #[test]
    fn rejects_inverted_thresholds() {
        let error = parse_args(["--warn", "98", "--critical", "95"].map(String::from)).unwrap_err();
        assert!(error.contains("lower"));
    }

    #[test]
    fn rejects_unknown_flags() {
        let error = parse_args(["--wat"].map(String::from)).unwrap_err();
        assert!(error.contains("unknown"));
    }
}
