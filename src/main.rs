mod strategies;
mod files;

use strategies::CompressionContext;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    // println!("Arguments: {:?}", args);

    println!("Welcome to file-compression in Rust!");
    println!("This is a simple file compression tool written in Rust.");
    println!("--------------------------------------");

    argument_validation(&args);

    do_work(&args[1], &args[2], &args[3], &args[4]);
}

fn menu() {
    println!("Usage: file-compression <input_file> <output_file> <operation> <algorithm>");
}

fn argument_validation(args: &[String]) {
    if args.len() != 5 {
        println!("Error: Not enough arguments provided.");
        menu();
        std::process::exit(1);
    }
}

fn do_work(input_file: &str, output_file: &str, operation: &str, algorithm: &str) {
    let alg: CompressionContext = CompressionContext::from(String::from(algorithm));
    
    if operation == "compress" {

        match alg.do_compression(input_file, output_file) {
            Ok(()) => (),
            Err(err) => {
                println!("Error during compression: {}", err);
                std::process::exit(1);
            }
        }

    } else if operation == "decompress" {
        
        match alg.do_decompression(input_file, output_file) {
            Ok(()) => (),
            Err(err) => {
                println!("Error during decompression: {}", err);
                std::process::exit(1);
            }
        }
    }

}