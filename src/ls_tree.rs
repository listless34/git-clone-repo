use flate2::read::ZlibDecoder;
use std::fs::File;
use std::io::{Read, Result};
use std::path::Path;

use crate::util::{get_dir_name, get_file_name, verify_sha};

struct FileComponents {
    _mode: String,
    _objectname: String,
    path_name: String,
}

impl FileComponents {
    fn new(buf: &[u8]) -> Result<(Self, usize)> {
        let mode_position = buf.iter().position(|&byte| byte == b' ').unwrap();
        let mode = String::from_utf8_lossy(&buf[..mode_position]).to_string();
        let name_position = buf[mode_position + 1..]
            .iter()
            .position(|&byte| byte == b'\0')
            .unwrap()
            + mode_position
            + 1;
        let path_name = String::from_utf8_lossy(&buf[mode_position + 1..name_position]).to_string();

        if name_position + 1 + 20 > buf.len() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Truncated SHA",
            ));
        }

        let objectname = buf[name_position + 1..name_position + 21]
            .iter()
            .map(|&bytes| format!("{:02x}", bytes))
            .collect::<String>();

        Ok((
            Self {
                _mode: mode,
                _objectname: objectname,
                path_name,
            },
            name_position + 22,
        ))
    }

    fn get_all(buffer: &[u8]) -> Result<Vec<Self>> {
        let mut contents = Vec::new();
        let mut i = 0;
        loop {
            if i > buffer.len() {
                break;
            }
            let (value, index) = FileComponents::new(&buffer[i..])?;
            contents.push(value);
            i += index;
        }

        Ok(contents)
    }

    fn print_file_names(contents: Vec<FileComponents>) -> Result<()> {
        for content in contents {
            println!("{}", format!("{}", content.path_name));
        }
        Ok(())
    }

    fn _pretty_print_contents(contents: Vec<FileComponents>) -> Result<()> {
        for content in contents {
            println!(
                "{}",
                format!(
                    "{}  {}  {}",
                    content._mode, content._objectname, content.path_name
                )
            );
        }
        Ok(())
    }
}

pub fn ls_tree_args(args: &[String]) -> Result<()> {
    if args.len() < 2 {
        eprintln!("Invalid command");
        return Ok(());
    };

    match args[0].as_str() {
        "--name-only" => {
            let sha = args[1].as_str();

            if verify_sha(&sha) {
                ls_tree_viewer(sha)?;
            } else {
                eprintln!("Invalid sha value");
            };
        }
        _ => eprintln!("Unknown command"),
    }

    Ok(())
}

fn ls_tree_viewer(sha: &str) -> Result<()> {
    let dir_name = get_dir_name(&sha);
    let file_name = get_file_name(&sha);
    let path = Path::new(".git")
        .join("objects")
        .join(dir_name)
        .join(file_name);

    let file = File::open(path)?;
    let mut decoder = ZlibDecoder::new(file);
    let mut buf = Vec::new();
    decoder.read_to_end(&mut buf)?;

    let header_end = buf
        .iter()
        .position(|&byte| byte == b'\0')
        .expect("No header found");

    let contents = FileComponents::get_all(&buf[header_end + 1..])?;
    // FileComponents::_pretty_print_contents(contents.clone())?;
    FileComponents::print_file_names(contents)?;
    Ok(())
}
