pub fn decompress(data: &[u8]) -> Result<String, &'static str> {

    if data.is_empty() {
        return Ok(String::new());
    }

    if data.len() % 2 != 0 {
        return Err("INVALID_RLE_DATA");
    }

    let mut output = Vec::<u8>::new();
    for i in (0..data.len()).step_by(2) {
        let count = data[i];
        if count == 0 {
            return Err("INVALID_RLE_DATA");
        }
        let byte = data[i + 1];
        for _ in 0..count {
            output.push(byte);
        }
    }
    String::from_utf8(output).map_err(|_| "INVALID_UTF8_DATA")
}

#[cfg(test)]
mod decompression_tests {
    use super::*;

    #[test]
    fn decompress_empty_input() {
        let result = decompress(&[]);
        assert_eq!(result.unwrap(), "");
    }

    #[test]
    fn decompress_single_character() {
        let result = decompress(&[1, b'A']);
        assert_eq!(result.unwrap(), "A");
    }

    #[test]
    fn decompress_repeated_characters() {
        let result = decompress(&[
            3, b'A',
            2, b'B',
            4, b'C'
        ]);

        assert_eq!(result.unwrap(), "AAABBCCCC");
    }

    #[test]
    fn decompress_unicode_characters() {
        let compressed = [
            1, 0xC3,
            1, 0xA8,
            1, 0xC3,
            1, 0xA8,
            1, 0xC3,
            1, 0xA8
        ];

        let result = decompress(&compressed);
        assert_eq!(result.unwrap(), "èèè");
    }

    #[test]
    fn decompress_odd_length_input() {
        let result = decompress(&[1, b'A', 2]);

        assert_eq!(result, Err("INVALID_RLE_DATA"));
    }

    #[test]
    fn decompress_zero_count() {
        let result = decompress(&[0, b'A']);

        assert_eq!(result, Err("INVALID_RLE_DATA"));
    }

    #[test]
    fn decompress_invalid_utf8() {
        let result = decompress(&[1, 0xFF]);

        assert_eq!(result, Err("INVALID_UTF8_DATA"));
    }

    #[test]
    fn decompress_255_repeated_bytes() {
        let result = decompress(&[255, b'A']);

        assert_eq!(result.unwrap(), "A".repeat(255));
    }

    #[test]
    fn decompress_256_repeated_bytes() {
        let result = decompress(&[
            255, b'A',
            1, b'A'
        ]);

        assert_eq!(result.unwrap(), "A".repeat(256));
    }
}