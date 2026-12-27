pub fn compress(data: &str) -> Result<Vec<u8>, &'static str> {

    let bytes = data.as_bytes();
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    Ok(compress_rle(bytes))
}

fn compress_rle(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::<u8>::new();
    let mut curr: usize = 0;
    let mut count: u8 = 0;
    let mut curr_byte: u8;
    let mut last_byte: u8 = bytes[0];
    while curr < bytes.len() {
        curr_byte = bytes[curr];
        if curr_byte == last_byte {
            count += 1;
            if count == 255 {
                output.push(count);
                output.push(last_byte);
                count = 0;
            }
        } else {
            if count > 0 {
                output.push(count);
                output.push(last_byte);
            }
            last_byte = curr_byte;
            count = 1;
        }
        curr += 1;
    }
    if count > 0 {
        output.push(count);
        output.push(last_byte);
    }
    println!("Compressing data: {:?}", output);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compress_empty_input() {
        let result = compress("");
        assert_eq!(result.unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn compress_single_character() {
        let result = compress("A");
        assert_eq!(result.unwrap(), vec![1, b'A']);
    }

    #[test]
    fn compress_repeated_characters() {
        let result = compress("AAABBCCCC");
        assert_eq!(
            result.unwrap(),
            vec![3, b'A', 2, b'B', 4, b'C']
        );
    }

    #[test]
    fn compress_different_characters() {
        let result = compress("ABCDE");
        assert_eq!(
            result.unwrap(),
            vec![
                1, b'A',
                1, b'B',
                1, b'C',
                1, b'D',
                1, b'E'
            ]
        );
    }

    #[test]
    fn compress_unicode_characters() {
        let result = compress("èèè");
        assert_eq!(
            result.unwrap(),
            vec![
                1, 0xC3,
                1, 0xA8,
                1, 0xC3,
                1, 0xA8,
                1, 0xC3,
                1, 0xA8
            ]
        );
    }

    #[test]
    fn compress_255_repeated_bytes() {
        let input = "A".repeat(255);
        let result = compress(&input);

        assert_eq!(result.unwrap(), vec![255, b'A']);
    }

    #[test]
    fn compress_256_repeated_bytes() {
        let input = "A".repeat(256);
        let result = compress(&input);

        assert_eq!(
            result.unwrap(),
            vec![255, b'A', 1, b'A']
        );
    }

    #[test]
    fn compress_510_repeated_bytes() {
        let input = "A".repeat(510);
        let result = compress(&input);

        assert_eq!(
            result.unwrap(),
            vec![255, b'A', 255, b'A']
        );
    }
}