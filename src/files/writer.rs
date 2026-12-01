pub fn write_file(file_path: &str, data: Vec<u8>) -> std::io::Result<()> {
    use std::fs::File;
    use std::io::Write;

    let mut file = File::create(file_path)?;
    file.write_all(&data)?;
    Ok(())
}

pub fn write_file_str(file_path: &str, data: String) -> std::io::Result<()> {
    use std::fs::File;
    use std::io::Write;

    let mut file = File::create(file_path)?;
    file.write_all(&data.as_bytes())?;
    Ok(())
}