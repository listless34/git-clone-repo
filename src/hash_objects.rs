use flate2::{Compression, write::ZlibEncoder};
use sha1::{Digest, Sha1};
use std::fs;
use std::io::prelude::*;
use std::path::Path;
use std::{
    fs::File,
    io::{Read, Result},
};

use crate::util::{get_dir_name, get_file_name};

pub fn hash_objects_args(args: &[String]) -> Result<()> {
    match args[0].as_str() {
        "-w" => {
            let filename = args[1].as_str();
            hash_file(filename)?;
        }
        _ => eprintln!("Unknown option"),
    };
    Ok(())
}

pub fn hash_file(filename: &str) -> Result<String> {
    let mut input = File::open(filename)?;
    let mut buf = Vec::new();
    input.read_to_end(&mut buf)?;

    let mut store = format!("blob {}\0", buf.len()).into_bytes();
    store.extend_from_slice(&buf);

    let mut hasher = Sha1::new();
    hasher.update(&store);
    let op = format!("{:x}", hasher.finalize());

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&store)?;
    let compressed = encoder.finish()?;

    let (dir_name, file_name) = (get_dir_name(&filename), get_file_name(&filename));
    let dir_path = Path::new(".git").join("objects").join(dir_name);
    fs::create_dir_all(&dir_path)?;

    let mut output = File::create(dir_path.join(file_name))?;
    output.write_all(&compressed)?;

    println!("{op}");
    Ok(op)
}
