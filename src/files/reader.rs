pub fn read_file(file_path: &str) -> std::io::Result<String> {
    use std::fs::File;
    use std::io::Read;

    let mut file = File::open(file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

pub fn read_file_vec(file_path: &str) -> std::io::Result<Vec<u8>> {
    use std::fs::File;
    use std::fs::metadata;
    use std::io::Read;

    let mut file = File::open(file_path)?;
    let metadata = metadata(&file_path).expect("unable to read metadata");
    let mut buffer = vec![0; metadata.len() as usize];
    file.read(&mut buffer)?;
    Ok(buffer)
}
