use crate::hash_objects::hash_file;
use crate::util::{get_dir_name, get_file_name, get_line_breakers};
use flate2::{Compression, write::ZlibEncoder};
use hex;
use is_executable::IsExecutable;
use sha1::{Digest, Sha1};
use std::fs::{self, File, create_dir_all};
use std::io::{Read, Result, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct TreeStructure {
    file_permission: String,
    file_sha: String,
    file_name: String,
}

impl TreeStructure {
    fn new(file_permission: String, file_sha: String, file_name: String) -> Result<Self> {
        Ok(Self {
            file_permission,
            file_sha,
            file_name,
        })
    }
}

enum FilePermissions {
    Regular,
    Executable,
    Directory,
}

impl FilePermissions {
    fn value(&self) -> String {
        match *self {
            FilePermissions::Regular => String::from("100644"),
            FilePermissions::Executable => String::from("100755"),
            FilePermissions::Directory => String::from("040000"),
        }
    }
}

struct FileStructure;

impl FileStructure {
    fn create_hashes(folder_content: &[PathBuf], dir_path: &Path) -> Result<Vec<TreeStructure>> {
        let mut out = Vec::with_capacity(folder_content.len());

        for file in folder_content {
            let full_path = match dir_path.join(file).canonicalize() {
                Ok(p) => p,
                Err(_) => continue,
            };

            let sha = if full_path.is_file() {
                match hash_file(full_path.to_str().unwrap()) {
                    Ok(s) => s,
                    Err(_) => continue,
                }
            } else {
                match write_tree(full_path.to_str().unwrap()) {
                    Ok(s) => s,
                    Err(_) => continue,
                }
            };

            let permission = if full_path.is_file() {
                if full_path.is_executable() {
                    FilePermissions::Executable.value()
                } else {
                    FilePermissions::Regular.value()
                }
            } else {
                FilePermissions::Directory.value()
            };

            out.push(TreeStructure::new(
                permission,
                sha,
                file.to_string_lossy().into_owned(),
            )?);
        }

        Ok(out)
    }
}

pub fn write_tree(path: &str) -> Result<String> {
    let files_list = get_files_from_dir(path)?;
    let mut buf = Vec::new();
    let gitignore_path = Path::new(path).join(".gitignore");

    if let Ok(mut gitignore) = fs::File::open(gitignore_path) {
        gitignore.read_to_end(&mut buf)?;
    }

    let file_names = get_all_names(&buf)?;
    let file_names: Vec<String> = file_names
        .iter()
        .map(|ele| {
            ele.as_str()
                .strip_prefix("/")
                .unwrap_or(ele)
                .strip_suffix("/")
                .unwrap_or(ele)
                .to_string()
        })
        .collect();

    let mut files_list: Vec<PathBuf> = files_list
        .into_iter()
        .filter(|file| !file_names.contains(&file.to_string_lossy().to_string()))
        .collect();

    files_list.sort();

    let (files_hash, content) = write_file(&files_list, Path::new(path))?;

    let dir_name = get_dir_name(&files_hash);
    let file_name = get_file_name(&files_hash);

    let git_path = Path::new("./").join(".git").join("objects").join(dir_name);
    create_dir_all(&git_path)?;

    let object_path = git_path.join(file_name);

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&content)?;
    let compressed = encoder.finish()?;

    let mut file = File::create(object_path)?;
    file.write_all(&compressed)?;
    file.flush()?;

    Ok(files_hash)
}

fn write_file(files_list: &[PathBuf], path: &Path) -> Result<(String, Vec<u8>)> {
    let files_content = FileStructure::create_hashes(files_list, path)?;
    let mut body = Vec::new();

    for content in files_content.iter() {
        write!(
            &mut body,
            "{} {}\0",
            content.file_permission, content.file_name
        )?;

        let sha_bytes = hex::decode(&content.file_sha)
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "bad sha"))?;

        body.extend_from_slice(&sha_bytes);
    }

    let header = format!("tree {}\0", body.len());

    let mut store = Vec::new();
    store.extend_from_slice(header.as_bytes());
    store.extend_from_slice(&body);

    let mut hasher = Sha1::new();
    hasher.update(&store);
    let hash = format!("{:x}", hasher.finalize());

    Ok((hash, store))
}

fn get_files_from_dir(dir_name: &str) -> Result<Vec<PathBuf>> {
    let path = Path::new(dir_name);
    let dir_list = fs::read_dir(path)?;
    let mut files_list = Vec::new();

    for entry in dir_list {
        let entry = entry?;
        let full_path = entry.path();

        if let Some(name) = full_path.file_name() {
            if name == ".git" || name == "target" {
                continue;
            }
        }

        let relative = full_path.strip_prefix(path).unwrap();
        files_list.push(relative.to_path_buf());
    }

    Ok(files_list)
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
        }

        let file = String::from_utf8_lossy(value).to_string();
        file_names.push(file);
        i += index;
    }

    Ok(file_names)
}
