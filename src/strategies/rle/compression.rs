pub fn compress(data: &str) -> Result<Vec<u8>, &'static str> {
    // Implement RLE compression algorithm here
    // This is a placeholder implementation
//    let data = read_file(&input_file);
    println!("RLE compression called with data: \n{}\n", data);
    return Ok("RLE compressed data".as_bytes().to_vec());
}