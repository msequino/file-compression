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

        do_compression(alg, input_file, output_file);

    } else if operation == "decompress" {
        
        do_decompression(alg, input_file, output_file);
    }

}

fn do_compression(alg: CompressionContext, input_file: &str, output_file: &str) {

    let data = files::reader::read_file(input_file).unwrap_or_else(|err| {
        println!("Error reading file: {}, {}", input_file, err);
        std::process::exit(1);
    });

    match alg.compress(&data) {
        Ok(compressed) => 
            files::writer::write_file(output_file, compressed).unwrap_or_else(|_| {
            println!("Error writing to file: {}", output_file);
            std::process::exit(1);
        }),
        Err(msg) => println!("Error {}", msg)
    }
}

fn do_decompression(alg: CompressionContext, input_file: &str, output_file: &str) {
    let data = files::reader::read_file_vec(input_file).unwrap_or_else(|err| {
        println!("Error reading file: {}, {}", input_file, err);
        std::process::exit(1);
    });

    match alg.decompress(&data) {
        Ok(decompressed) => 
            files::writer::write_file_str(output_file, decompressed).unwrap_or_else(|_| {
            println!("Error writing to file: {}", output_file);
            std::process::exit(1);
        }),
        Err(msg) => println!("Error {}", msg)
    }
}