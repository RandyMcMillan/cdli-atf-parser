use std::env;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::process::ExitCode;

use cdli_atf_parser::parse_atf;

const USAGE: &str = "Usage: atf_parser [INPUT.atf] [MONO.txt] [PARALLEL.tsv]\n\
\n\
Defaults:\n\
  INPUT.atf    cdliatf_unblocked.atf\n\
  MONO.txt     sumerian_mono.txt\n\
  PARALLEL.tsv sumerian_en_parallel.tsv";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("atf_parser: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    if args.len() > 3 {
        eprintln!("{USAGE}");
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected at most three arguments",
        ));
    }

    let input_path = args
        .first()
        .map(String::as_str)
        .unwrap_or("cdliatf_unblocked.atf");
    let mono_path = args
        .get(1)
        .map(String::as_str)
        .unwrap_or("sumerian_mono.txt");
    let parallel_path = args
        .get(2)
        .map(String::as_str)
        .unwrap_or("sumerian_en_parallel.tsv");

    let file = File::open(input_path)?;
    let reader = BufReader::new(file);
    let mut mono_out = BufWriter::new(File::create(mono_path)?);
    let mut parallel_out = BufWriter::new(File::create(parallel_path)?);

    let stats = parse_atf(reader, &mut mono_out, &mut parallel_out)?;
    mono_out.flush()?;
    parallel_out.flush()?;

    println!(
        "Saved {} monolingual lines -> {mono_path}",
        stats.monolingual_lines
    );
    println!(
        "Saved {} parallel pairs    -> {parallel_path}",
        stats.parallel_pairs
    );

    Ok(())
}
