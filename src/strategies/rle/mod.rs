use crate::strategies::CompressionContext;

pub mod compression;
pub mod decompression;

const DISPLAY_NAME: &str = "RLE";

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