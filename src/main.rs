mod strategies;
mod files;

use strategies::CompressionContext;
use std::{env, fs};

use crate::strategies::{huffman, rle};

enum ReturnCode {
    Ok = 0,
    NotEnoughArguments = 1,
    CompressionError = 2,
    DecompressionError = 3,
    InvalidArguments = 4,
}

enum Operation {
    Compress,
    Decompress,
}
impl PartialEq for Operation {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Operation::Compress, Operation::Compress) => true,
            (Operation::Decompress, Operation::Decompress) => true,
            _ => false,
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    // println!("Arguments: {:?}", args);

    println!("Welcome to file-compression in Rust!");
    println!("This is a simple file compression tool written in Rust.");

    let (operation, algorithm) = argument_validation(&args);
    
    do_work(&args[1], &args[2], operation, algorithm);

    std::process::exit(ReturnCode::Ok as i32);
}

fn menu() {
    println!("Usage: file-compression <input_file> <output_file> <operation> <algorithm>");
}

fn argument_validation(args: &[String]) -> (Operation, CompressionContext) {
    if args.len() != 5 {
        println!("Error: Not enough arguments provided.");
        menu();
        std::process::exit(ReturnCode::NotEnoughArguments as i32);
    }
    let operation = match args[3].to_lowercase().as_str() {
        "compress" => Operation::Compress,
        "decompress" => Operation::Decompress,
        _ => {
            println!("Error: Invalid operation provided.");
            menu();
            std::process::exit(ReturnCode::InvalidArguments as i32);
        }
    };


    let alg = match args[4].to_lowercase().as_str() {
        "rle" => rle::build(), 
        "huffman" => huffman::build(),
        _ => {
            println!("Error: Invalid algorithm provided.");
            menu();
            std::process::exit(ReturnCode::InvalidArguments as i32);
        }
    };


    (operation, alg)

}

fn do_work(input_file: &str, output_file: &str, operation: Operation, algorithm: CompressionContext) {
    
    if operation == Operation::Compress {
        println!("Compressing file: {} using algorithm: {}", input_file, algorithm);
        match algorithm.do_compression(input_file, output_file) {
            Ok(()) => {
                println!("Compression completed successfully. Output file: {}", output_file);
                println!("Original size input file: {} -> {} bytes", input_file, compute_size(input_file).unwrap());
                println!("Compressed size input file: {} -> {} bytes", output_file, compute_size(output_file).unwrap());
                ()
            },
            Err(err) => {
                println!("Error during compression: {}", err);
                std::process::exit(ReturnCode::CompressionError as i32);
            }
        }

    } else if operation == Operation::Decompress {
        println!("Decompressing file: {} using algorithm: {}", input_file, algorithm);
        match algorithm.do_decompression(input_file, output_file) {
            Ok(()) => {
                println!("Decompression completed successfully. Output file: {}", output_file);
                println!("Original size input file: {} -> {} bytes", input_file, compute_size(input_file).unwrap());
                println!("Decompressed size input file: {} -> {} bytes", output_file, compute_size(output_file).unwrap());
                ()
            },
            Err(err) => {
                println!("Error during decompression: {}", err);
                std::process::exit(ReturnCode::DecompressionError as i32);
            }
        }
    }

}

fn compute_size(source: &str) -> Result<u64, std::io::Error> {
    // Placeholder for size computation logic
    let metadata = fs::metadata(source)?;
    Ok(metadata.len())
}