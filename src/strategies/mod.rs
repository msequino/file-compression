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

    pub fn compress(&self, input_file: &str) -> Result<Vec<u8>, &'static str> {
        (self.compression_strategy)(input_file)
    }

    pub fn decompress(&self, input_file: &[u8]) -> Result<String, &'static str> {
        ((self.decompression_strategy))(input_file)
    }
}