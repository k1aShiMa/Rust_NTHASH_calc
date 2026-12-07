use md4::{Md4, Digest};
use std::io::{self, Write};
use base64::{Engine as _, engine::general_purpose};

fn main() {
    print!("Enter base64 blob: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");

    let input = input.trim();

    let decoded = general_purpose::STANDARD.decode(input).expect("Invalid base64");

    let hash = Md4::digest(&decoded);

    println!("{}", hex::encode(hash));
}