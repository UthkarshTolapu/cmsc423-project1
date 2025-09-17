use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;
use serde_json::json;

fn main() {
    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: fasta_stats <input_file>");
        process::exit(1);
    }

    let filename = &args[1];
    let file = File::open(filename).unwrap_or_else(|err| {
        eprintln!("Error opening file {}: {}", filename, err);
        process::exit(1);
    });

    let reader = BufReader::new(file);

    // Stats variables
    let mut num_records: usize = 0;
    let mut total_len: usize = 0;
    let mut min_len: Option<usize> = None;
    let mut max_len: usize = 0;

    let mut count_a: usize = 0;
    let mut count_c: usize = 0;
    let mut count_g: usize = 0;
    let mut count_t: usize = 0;

    // Record parsing
    let mut current_seq = String::new();

    for line in reader.lines() {
        let line = line.unwrap_or_else(|err| {
            eprintln!("Error reading line: {}", err);
            process::exit(1);
        });

        if line.starts_with('>') {
            // Finish previous record (if any)
            if !current_seq.is_empty() {
                process_record(
                    &current_seq,
                    &mut num_records,
                    &mut total_len,
                    &mut min_len,
                    &mut max_len,
                    &mut count_a,
                    &mut count_c,
                    &mut count_g,
                    &mut count_t,
                );
                current_seq.clear();
            }
        } else {
            // Append sequence (strip whitespace just in case)
            current_seq.push_str(line.trim());
        }
    }

    // Handle last record
    if !current_seq.is_empty() {
        process_record(
            &current_seq,
            &mut num_records,
            &mut total_len,
            &mut min_len,
            &mut max_len,
            &mut count_a,
            &mut count_c,
            &mut count_g,
            &mut count_t,
        );
    }

    if num_records == 0 {
        eprintln!("No records found in file.");
        process::exit(1);
    }

    let mean_len = total_len as f64 / num_records as f64;

    // Create JSON output
    let output = json!({
        "min_len": min_len.unwrap_or(0),
        "max_len": max_len,
        "mean_len": mean_len,
        "tot_len": total_len,
        "num_records": num_records,
        "count_a": count_a,
        "count_c": count_c,
        "count_g": count_g,
        "count_t": count_t
    });

    println!("{}", output.to_string());
}

fn process_record(
    seq: &str,
    num_records: &mut usize,
    total_len: &mut usize,
    min_len: &mut Option<usize>,
    max_len: &mut usize,
    count_a: &mut usize,
    count_c: &mut usize,
    count_g: &mut usize,
    count_t: &mut usize,
) {
    let len = seq.len();
    *num_records += 1;
    *total_len += len;
    *min_len = Some(match *min_len {
        Some(v) => v.min(len),
        None => len,
    });
    *max_len = (*max_len).max(len);

    for c in seq.chars() {
        match c {
            'A' | 'a' => *count_a += 1,
            'C' | 'c' => *count_c += 1,
            'G' | 'g' => *count_g += 1,
            'T' | 't' => *count_t += 1,
            _ => {} // ignore unexpected characters
        }
    }
}
