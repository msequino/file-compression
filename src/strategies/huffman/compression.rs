use crate::strategies::huffman::{MAGIC_NUMBER, Node, NodeKind, VERSION};


pub fn compress(data: &str) -> Result<Vec<u8>, &'static str> {
    
    let data_len = match u64::try_from(data.len()) {
        Ok(l) => l,
        Err(err) => {
            println!("Error building Huffman tree: {}", err);
            return Err("INPUT_INVALID");
        }      
    };

    if data_len == 0 {

        // Creazione header
        let header = serialize_header(None);
        
        let output = build_compressed_file(&header, None);

        return Ok(output);

    }
    // Calcolo frequenze carattere nel testo
    let frequencies = calculate_frequencies(&data);
        
    // Definizione albero di Huffman
    let huffman_tree = match build_huffman_tree(frequencies) {
        Ok(tree) => tree,
        Err(err) => {
            println!("Error building Huffman tree: {}", err);
            return Err(err);
        }      
    };
    // Creazione mappa con caratteri e codici binari
    let codes = cross_huffman_tree(&huffman_tree);
    
    // Costruzione output
    let (serialized_tree, tree_size) = match serialize_tree(&huffman_tree) {
        Ok((a, b)) => (a, b),
        Err(err) => {
            println!("Error serializing tree: {}", err);
            return Err(err);
        }
    };

    // Compressione testo
    let (payload, total_bits  ) = match convert_to_bytes(&codes, &data) {
        Ok((a, b)) => (a, b),
        Err(err) => {
            println!("Error compressing data: {}", err);
            return Err(err);
        }      
    };

    // Creazione header
    let header = serialize_header(Some((tree_size, total_bits, data_len)));
    
    let output = build_compressed_file(&header, Some((serialized_tree, &payload)));

    Ok(output)
}

fn build_compressed_file(header: &[u8], body: Option<(Vec<u8>, &[u8])>) -> Vec<u8> {
    let mut output = Vec::new();
    output.extend_from_slice(header);
    if let Some((serialized_tree, payload)) = body {
        output.extend_from_slice(&serialized_tree);
        output.extend_from_slice(payload);
    } else if let None = body {
        output.extend_from_slice(Vec::new().as_slice());
        output.extend_from_slice(Vec::new().as_slice());
    }
    output
}

fn calculate_frequencies(data: &str) -> std::collections::HashMap<char, usize> {
    let mut frequencies = std::collections::HashMap::new();
    for c in data.chars() {
        *frequencies.entry(c).or_insert(0) += 1;
    }
    
    frequencies
}

fn build_huffman_tree(
    frequencies: std::collections::HashMap<char, usize>
) -> Result<Node, &'static str> {
    fn initial_heap(
        frequencies: std::collections::HashMap<char, usize>
    ) -> std::collections::BinaryHeap<Node> {
        let mut heap = std::collections::BinaryHeap::new();
        for (c, freq) in frequencies {
            heap.push(Node {
                kind: NodeKind::Leaf(c),
                frequency: freq,
            });
        }
        heap
    }

    // Costruzione heap iniziale
    let mut heap = initial_heap(frequencies);

    while heap.len() > 1 {
        let left = heap.pop().ok_or("Heap is empty")?;
        let right = heap.pop().ok_or("Heap is empty")?;
        let lfrequency = left.frequency;
        let rfrequency = right.frequency;

        let parent = Node {
            kind: NodeKind::Internal(Box::new(left), Box::new(right)),
            frequency: lfrequency + rfrequency,
        };
        heap.push(parent);
    }
    heap.pop().ok_or("EMPTY_HEAP")
}

fn cross_huffman_tree(node: &Node) -> std::collections::HashMap<char, String> {
    fn internal_cross_huffman_tree(node: &Node, prefix: String, codes: &mut std::collections::HashMap<char, String>) {
        match &node.kind {
            NodeKind::Leaf(c) => {
                codes.insert(*c, prefix);
            }
            NodeKind::Internal(left, right) => {
                internal_cross_huffman_tree(left, format!("{}0", prefix), codes);
                internal_cross_huffman_tree(right, format!("{}1", prefix), codes);
            }
        }
    }

    let mut codes = std::collections::HashMap::new();
    match &node.kind {
        NodeKind::Leaf(c) => {
            codes.insert(*c, String::from("0"));
            return codes;
        }
        NodeKind::Internal(_, _) => {}
    }
    internal_cross_huffman_tree(node, String::new(), &mut codes);

    codes
}

fn convert_to_bytes(codes: &std::collections::HashMap<char, String>, data: &str) -> Result<(Vec<u8>, u64), &'static str> {
    let mut bytes = Vec::new();
    let mut current_byte = 0u8;
    let mut bit_count = 0;
    let mut total_bits = 0;

    for c in data.chars() {
        if let Some(code) = codes.get(&c) {
            for bit in code.chars() {
                if bit == '1' {
                    current_byte |= 1 << (7 - bit_count);
                }
                bit_count += 1;
                total_bits += 1;

                if bit_count == 8 {
                    bytes.push(current_byte);
                    current_byte = 0;
                    bit_count = 0;
                }
            }
        } else if let None = codes.get(&c) {
            return Err("INVALID_CONVERSION")
        }
    }

    if bit_count > 0 {
        bytes.push(current_byte);
    }

    match u64::try_from(total_bits) {
        Ok(size) => Ok((bytes, size)),
        Err(_) => Err("BYTES_CONVERSION_ERR")
    }
}

fn serialize_tree(node: &Node) -> Result<(Vec<u8>, u64), &'static str> {
    fn _serialize_tree(node: &Node) -> Vec<u8> {
        let mut bytes = Vec::new();
        match &node.kind {
            NodeKind::Leaf(c) => {
                bytes.push(0);
                bytes.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
            NodeKind::Internal(left, right) => {
                bytes.push(1);
                bytes.extend(_serialize_tree(left));
                bytes.extend(_serialize_tree(right));
            }
        }
        bytes
    }

    let serialized_tree = _serialize_tree(node);

    match u64::try_from(serialized_tree.len()) {
        Ok(tree_size) => Ok((serialized_tree, tree_size)),
        Err(_) => Err("TREE_SIZE_ERROR")
    }

}

fn serialize_header(
    header: Option<(u64, u64, u64)>,
) -> Vec<u8> {
    let mut _header = Vec::new();
    _header.extend(&MAGIC_NUMBER);
    _header.push(VERSION);
    if let Some((tree_size, valid_bits, original_size)) = header {
        _header.extend(&tree_size.to_le_bytes());
        _header.extend(&valid_bits.to_le_bytes());
        _header.extend(&original_size.to_le_bytes());
    } else {
        _header.extend(&0u64.to_le_bytes());
        _header.extend(&0u64.to_le_bytes());
        _header.extend(&0u64.to_le_bytes());
    }
    _header
}