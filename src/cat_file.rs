use flate2::read::ZlibDecoder;
use std::io::{Result, prelude::*};

pub fn cat_file_args(args: &[String]) -> Result<()> {
    if args[0].as_str() == "-p" {
        let hash = args[1].clone();
        pretty_print(hash)?;
    }
    Ok(())
}

fn pretty_print(hash: String) -> Result<()> {
    let path = hash.get(..2).unwrap();
    let filename = hash.get(2..).unwrap();
    let file_path = format!(".git/objects/{path}/{filename}");
    let og_file = std::fs::File::open(file_path)?;
    let mut file = ZlibDecoder::new(og_file);
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let final_content = contents.split("\x00").last().unwrap();
    print!("{final_content}");
    Ok(())
}
