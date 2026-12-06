use crate::strategies::CompressionContext;

pub mod compression;
pub mod decompression;

const DISPLAY_NAME: &str = "Huffman";

const MAGIC_NUMBER_SIZE: usize = 3;
const MAGIC_NUMBER: [u8; MAGIC_NUMBER_SIZE + 1] = *b"MANU";
const VERSION: u8 = 0x01;
const HEADER_LENGTH: usize = 29;
const HEADER_LENGTH_U64: u64 = 29;

const TREE_START_OFFSET: usize = 5;
const VALID_BITS_START_OFFSET: usize = 13;
const ORIGINAL_SIZE_START_OFFSET: usize = 21;
enum NodeKind {
    Leaf(char),
    Internal(Box<Node>, Box<Node>),
}

struct Node {
    kind: NodeKind,
    frequency: usize,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.frequency == other.frequency
    }
}
impl Eq for Node { }

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Node { 
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.frequency.cmp(&other.frequency).reverse()
    }
}

pub fn build() -> CompressionContext {
    CompressionContext::new(
        compression::compress
        , decompression::decompress
        , DISPLAY_NAME)
}

#[cfg(test)]
mod round_trip_tests {
    use super::*;

    #[test]
    fn round_trip_ascii() {
        let input = "AAABBCCCC";

        let compressed = compression::compress(input).unwrap();
        let decompressed = decompression::decompress(&compressed).unwrap();

        assert_eq!(decompressed, input);
    }

    #[test]
    fn round_trip_unicode() {
        let input = "Ciao èèè 世界";

        let compressed = compression::compress(input).unwrap();
        let decompressed = decompression::decompress(&compressed).unwrap();

        assert_eq!(decompressed, input);
    }

    #[test]
    fn round_trip_empty() {
        let input = "";

        let compressed = compression::compress(input).unwrap();
        let decompressed = decompression::decompress(&compressed).unwrap();

        assert_eq!(decompressed, input);
    }

    #[test]
    fn round_trip_long_sequence() {
        let input = "A".repeat(1000);

        let compressed = compression::compress(&input).unwrap();
        let decompressed = decompression::decompress(&compressed).unwrap();

        assert_eq!(decompressed, input);
    }
}