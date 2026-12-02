use crate::files;

impl From<String> for CompressionContext {
    fn from(alg: String) -> Self {
        match alg.to_lowercase().as_str() {
            "rle" => CompressionContext::new(rle::compression::compress, rle::decompression::decompress),
            "huffman" => CompressionContext::new(huffman::compression::compress, huffman::decompression::decompress),
            _ => std::process::exit(1)

        }
    }
}

type CompressionStrategy = fn(input_file: &str) -> Result<Vec<u8>, &'static str>;
type DecompressionStrategy = fn(input_file: &[u8]) -> Result<String, &'static str>;

pub mod rle;
pub mod huffman;

pub struct CompressionContext {
    compression_strategy: CompressionStrategy,
    decompression_strategy: DecompressionStrategy,
}

impl CompressionContext {
    pub fn new(compression_strategy: CompressionStrategy, decompression_strategy: DecompressionStrategy) -> Self {
        CompressionContext { compression_strategy, decompression_strategy }
    }

    pub fn do_compression(&self, input_file: &str, output_file: &str) -> Result<(), &'static str> {
        let data = match files::reader::read_file(input_file) {
            Ok(data) => data,
            Err(err) => {
                println!("Error reading file: {}, {}", input_file, err);
                return Err("FILE_READ_ERROR");
            }
        };

        let compressed = self.compress(&data)?;
        match files::writer::write_file(output_file, compressed) {
            Ok(_) => (),
            Err(err) => {
                println!("Error writing to file: {}, {}", output_file, err);
                return Err("FILE_WRITE_ERROR");
            }
        }
        Ok(())
    }


    pub fn do_decompression(&self, input_file: &str, output_file: &str) -> Result<(), &'static str> {
        let data = match files::reader::read_file_vec(input_file) {
            Ok(data) => data,
            Err(err) => {
                println!("Error reading file: {}, {}", input_file, err);
                return Err("FILE_READ_ERROR");
            }
        };

        let decompressed = self.decompress(&data)?;
        match files::writer::write_file_str(output_file, decompressed) {
            Ok(_) => (),
            Err(err) => {
                println!("Error writing to file: {}, {}", output_file, err);
                return Err("FILE_WRITE_ERROR");
            }
        }
        Ok(())
    }
    fn compress(&self, input_file: &str) -> Result<Vec<u8>, &'static str> {
        (self.compression_strategy)(input_file)
    }

    fn decompress(&self, input_file: &[u8]) -> Result<String, &'static str> {
        ((self.decompression_strategy))(input_file)
    }
}