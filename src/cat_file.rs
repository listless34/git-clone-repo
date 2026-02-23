use flate2::read::ZlibDecoder;
use std::{
    io::{Result, prelude::*},
    path::Path,
};

use crate::util::{get_dir_name, get_file_name};

pub fn cat_file_args(args: &[String]) -> Result<()> {
    if args[0].as_str() == "-p" {
        let hash = args[1].clone();
        pretty_print(hash)?;
    }
    Ok(())
}

fn pretty_print(hash: String) -> Result<()> {
    let dirname = get_dir_name(&hash);
    let filename = get_file_name(&hash);
    let file_path = Path::new(".git")
        .join("objects")
        .join(dirname)
        .join(filename);
    let og_file = std::fs::File::open(file_path)?;
    let mut file = ZlibDecoder::new(og_file);
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let final_content = contents.split("\x00").last().unwrap();
    print!("{final_content}");
    Ok(())
}
