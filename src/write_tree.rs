use std::fs;
use std::io::{Read, Result};
use std::path::Path;

use crate::util::get_line_breakers;

pub fn write_tree() -> Result<()> {
    let path = Path::new("./");
    let dir_list = fs::read_dir(path)?;
    let mut files_list = Vec::new();

    for entry in dir_list {
        let entry = entry?;
        let full_path = entry.path();
        let relative = full_path.strip_prefix(path).unwrap();

        files_list.push(relative.to_path_buf());
        println!("{:?}", relative);
    }

    let mut gitignore = fs::File::open(".gitignore")?;
    let mut buf = Vec::new();
    gitignore.read_to_end(&mut buf).unwrap();

    let file_names = get_all_names(&buf)?;
    let file_names: Vec<String> = file_names
        .iter()
        .map(|ele| {
            ele.as_str()
                .strip_prefix("/")
                .unwrap_or_else(|| ele)
                .to_string()
        })
        .collect();
    dbg!(file_names);

    Ok(())
}

fn get_all_names(buf: &[u8]) -> Result<Vec<String>> {
    let mut file_names = Vec::new();
    let mut i = 0;

    while i < buf.len() {
        let (value, index) = get_line_breakers(&buf[i..]).unwrap();

        if index == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Parser did not advance",
            ));
        };

        let file = String::from_utf8_lossy(value).to_string();
        file_names.push(file);
        i += index;
    }

    Ok(file_names)
}
