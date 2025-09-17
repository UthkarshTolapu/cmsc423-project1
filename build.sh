#!/usr/bin/env bash

TOP_DIR="$(dirname "$0")"

# Build the Rust project in release mode
cargo build --release

# Copy the compiled binary to the top-level directory and rename it to fasta_stats
cp target/release/f2025_project1_sample "$TOP_DIR/fasta_stats"

# Make sure it’s executable
chmod +x "$TOP_DIR/fasta_stats"