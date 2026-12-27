use crate::strategies::huffman::{HEADER_LENGTH, HEADER_LENGTH_U64, MAGIC_NUMBER, MAGIC_NUMBER_SIZE, Node, NodeKind, ORIGINAL_SIZE_START_OFFSET, TREE_START_OFFSET, VALID_BITS_START_OFFSET};

pub fn decompress(data: &[u8]) -> Result<String, &'static str> {


    let (tree_size, valid_bits, original_size) = match deserialize_header(data) {
        Ok((_, tree_size, valid_bits, original_size)) => (tree_size, valid_bits, original_size),
        Err(msg) => return Err(msg)
    };

    let serialized_tree = match extract_serialized_tree(tree_size, data) {
        Ok(st) => st,
        Err(_) => return Err("SERIALIZED_TREE_RECOVERY_ERROR")
    };

    if tree_size == 0 {
        if original_size != 0 {
            return Err("ORIGINAL_SIZE_NOT_VALID")
        }
        return Ok(String::new())
    }

    let tree = match deserialize_tree(serialized_tree, tree_size) {
        Ok(t) => t,
        Err(msg) => return Err(msg)
    };

    let tree_usize = usize::try_from(tree_size).map_err(|_| "TREE_SIZE_CONVERSION_ERROR")?;
    let offset = tree_usize.checked_add(HEADER_LENGTH).ok_or("OFFSET_NOT_VALID")?;

    let body = match data.get(offset ..) {
        Some(b) => b,
        None => return Err("BODY_NOT_FOUND")
    };

    let text = convert_to_string(&tree, body, valid_bits, original_size)?;

    Ok(text)
}

fn deserialize_header(
    data: &[u8]
) -> Result<(u8, u64, u64, u64), &'static str> {

    // FIXME: Check if the data length is at least HEADER_LENGTH before accessing slices, what happend with the below checks?
    if HEADER_LENGTH > data.len() {
        return Err("HEADER_LENGTH_NOT_VALID")
    }
    
    let magic_number: &[u8] = &data[0 ..MAGIC_NUMBER_SIZE];

    if magic_number != MAGIC_NUMBER {
        return Err("MAGIC_NUMBER_NOT_VALID")
    }

    let version: u8 = match data[MAGIC_NUMBER_SIZE ..= MAGIC_NUMBER_SIZE].try_into() {
        Ok(size) => u8::from_le_bytes(size),
        Err(_) => return Err("VERSION_ERROR")
    };
    let tree_size = match data[TREE_START_OFFSET .. TREE_START_OFFSET + 8].try_into() {
        Ok(size) => u64::from_le_bytes(size),
        Err(_) => return Err("TREE_SIZE_LENGTH_ERROR")
    };
    let valid_bits = match data[VALID_BITS_START_OFFSET .. VALID_BITS_START_OFFSET + 8].try_into() {
        Ok(size) => u64::from_le_bytes(size),
        Err(_) => return Err("VALID_BITS_ERROR")
    };
    let original_size = match data[ORIGINAL_SIZE_START_OFFSET .. ORIGINAL_SIZE_START_OFFSET + 8].try_into() {
        Ok(size) => u64::from_le_bytes(size),
        Err(_) => return Err("ORIGINAL_SIZE_LENGTH_ERROR")
    };
    Ok((version, tree_size, valid_bits, original_size))
}

fn deserialize_tree(data: &[u8], tree_size: u64) -> Result<Node, &'static str> {
    fn utf8_char_length(first_byte: u8) -> Result<usize, &'static str> {
        if (0x00..=0x7F).contains(&first_byte) {
            Ok(1)
        } else if (0xC2..=0xDF).contains(&first_byte) {
            Ok(2)
        } else if (0xE0..=0xEF).contains(&first_byte) {
            Ok(3)
        } else if (0xF0..=0xF4).contains(&first_byte) {
            Ok(4)
        } else {
            Err("INVALID_UTF8_FIRST_BYTE")
        }
    }
    fn _deserialize_tree(data: &[u8], position: &mut usize) -> Result<Node, &'static str> {
        match data.get(*position) {
            Some(0x00) => {
                // Leaf
                let len = utf8_char_length(*data.get(*position + 1).ok_or("LEAF_DATA_NOT_FOUND")?)?;
                let char = match str::from_utf8(data.get(*position + 1 .. *position + 1 + len).ok_or("LEAF_DATA_NOT_FOUND")?) {
                    Ok(v) => {
                        if v.chars().count() != 1 {
                            return Err("LEAF_DATA_NOT_VALID")
                        }
                        v.chars().nth(0).ok_or("LEAF_DATA_NOT_FOUND")?
                    },
                    Err(_) => return Err("INVALID_UTF8_SEQUENCE"),
                };
                *position += 1 + len;
                Ok(Node {
                    kind: NodeKind::Leaf(char),
                    frequency: 0
                })
            }
            Some(0x01) => {
                // Internal
                *position += 1;
                Ok(Node {
                    kind: NodeKind::Internal(
                        Box::new(_deserialize_tree(data, position)?)
                        , Box::new(_deserialize_tree(data, position)?)
                    ),
                    frequency: 0
                })
            }
            Some(_) => {
                // Marker non valido
                return Err("INVALID_MARKER")
            }
            None => {
                // Albero vuoto o dati insufficienti
                return Err("TREE_DATA_NOT_FOUND")
            }
        }
    }

    let position = &mut 0;
    match _deserialize_tree(data, position) {
        Ok(node) => {
            if *position != tree_size.try_into().map_err(|_| "TREE_SIZE_CONVERSION_ERROR")? {
                return Err("TREE_DATA_NOT_FULLY_CONSUMED")
            }

            Ok(node)
        },
        Err(msg) => Err(msg)
    }
}

fn extract_serialized_tree(tree_size: u64, data: &[u8]) -> Result<&[u8], &'static str> {

    let offset_u64 = tree_size.checked_add(HEADER_LENGTH_U64).ok_or("OFFSET_NOT_VALID")?;
    let offset = usize::try_from(offset_u64).map_err(|_| "OFFSET_CONVERSION_ERROR")?;

    if offset > data.len() {
        return Err("TREE_TOO_SMALL")
    }

    Ok(&data[HEADER_LENGTH .. offset])
}

fn convert_to_string(tree: &Node, data: &[u8], valid_bits: u64, original_size: u64) -> Result<String, &'static str> {
    fn _convert_to_string(tree: &Node, data: &[u8], valid_bits: u64) -> String {
        let mut result = String::new();
        let mut current_node = tree;
        let mut bit_index = 0;
        let total_bits = valid_bits as usize;

        if let NodeKind::Leaf(c) = &tree.kind {
            for byte in data {
                for i in 0..8 {
                    if bit_index >= total_bits {
                        break;
                    }

                    let bit = (byte >> (7 - i)) & 1;

                    if bit != 0 {
                        return result;
                    }

                    result.push(*c);
                    bit_index += 1;
                }
            }

            return result;
        }

        for byte in data {
            for i in 0..8 {
                if bit_index >= total_bits {
                    break;
                }

                let bit = (byte >> (7 - i)) & 1;

                current_node = match &current_node.kind {
                    NodeKind::Internal(left, right) => {
                        if bit == 0 { left } else { right }
                    }
                    NodeKind::Leaf(_) => return result,
                };

                if let NodeKind::Leaf(c) = &current_node.kind {
                    result.push(*c);
                    current_node = tree;
                };

                bit_index += 1;
            }
        }

        // Handle the case where the last character is a leaf node
        if let NodeKind::Leaf(c) = &current_node.kind {
            result.push(*c);
        }

        result
    }

    let result = _convert_to_string(tree, data, valid_bits);
    let result_len_u64 = u64::try_from(result.len()).map_err(|_| "RESULT_LENGTH_CONVERSION_ERROR")?;
    println!("Decompressed data length: {}, Original size: {}", result_len_u64, original_size);
    if result_len_u64 != original_size {
        return Err("DECOMPRESSED_DATA_SIZE_MISMATCH");
    }
    Ok(result)
}

#[cfg(test)]
mod decompression_tests {
    use super::*;

    #[test]
    fn decompress_empty_input() {
        let result = decompress(&[]);
        assert_eq!(result, Err("HEADER_LENGTH_NOT_VALID"));
    }

    #[test]
    fn decompress_invalid_magic_number() {
        let data = [
            0, 0, 0, 0, // MAGIC_NUMBER
            1, // VERSION (invalid)
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0];
        let result = decompress(&data);
        assert_eq!(result, Err("MAGIC_NUMBER_NOT_VALID"));
    }

    #[test]
    fn decompress_empty_text() {
        let data = [
            77, 65, 78, 85, // MAGIC_NUMBER
            1, // VERSION (invalid)
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0];
        let result = decompress(&data);
        assert_eq!(result, Ok(String::from("")));
    }

    #[test]
    fn decompress_wrong_original_size() {
        let data = [
            77, 65, 78, 85, // MAGIC_NUMBER
            1, // VERSION (invalid)
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 1];
        let result = decompress(&data);
        assert_eq!(result, Err("ORIGINAL_SIZE_NOT_VALID"));
    }

    #[test]
    fn decompress_invalid_tree_size() {
        let data = [
            77, 65, 78, 85, // MAGIC_NUMBER
            1, // VERSION (invalid)
            0, 0, 0, 0, 0, 0, 0, 1,
            0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 1];
        let result = decompress(&data);
        assert_eq!(result, Err("SERIALIZED_TREE_RECOVERY_ERROR"));
    }

    #[test]
    fn decompress_invalid_tree_data() {
        let data = [
            77, 65, 78, 85, // MAGIC_NUMBER
            1, // VERSION (invalid)
            8, 0, 0, 0, 0, 0, 0, 0,
            14, 0, 0, 0, 0, 0, 0, 0,
            9, 0, 0, 0, 0, 0, 0, 0, 
            1, 0, 67, 1, 0, 66, 0, 65, 254, 128]; // Invalid tree data
        let result: Result<String, &str> = decompress(&data);
        assert_eq!(result, Ok("AAABBCCCC".to_string()));
    }

    // [77, 65, 78, 85, 1, 8, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 1, 0, 67, 1, 0, 66, 0, 65, 254, 128]
}