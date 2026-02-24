use crate::hash_objects::hash_file;
use crate::util::get_line_breakers;
use is_executable::IsExecutable;
use std::fs;
use std::io::{Read, Result};
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct TreeStructure {
    file_permission: String,
    file_type: String,
    file_sha: String,
    file_name: String,
}

impl TreeStructure {
    fn new(
        file_permission: String,
        file_type: String,
        file_sha: String,
        file_name: String,
    ) -> Result<Self> {
        Ok(Self {
            file_permission,
            file_type,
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

#[derive(Debug)]
struct FileStructure {
    blob: Vec<PathBuf>,
    tree: Vec<PathBuf>,
}

impl FileStructure {
    fn new(folder_content: Vec<&PathBuf>) -> Result<Self> {
        let tree: Vec<PathBuf> = folder_content
            .iter()
            .filter(|&&file| file.is_dir())
            .map(|&p| p.clone())
            .collect();

        let blob: Vec<PathBuf> = folder_content
            .iter()
            .filter(|&&file| file.is_file())
            .map(|&p| p.clone())
            .collect();

        Ok(Self { blob, tree })
    }

    fn create_hashes(folder_content: Vec<&PathBuf>) -> Result<()> {
        let Self { blob, tree } = FileStructure::new(folder_content.clone())?;

        let file_hashes: Vec<String> = folder_content
            .iter()
            .map(|&file| {
                if blob.contains(file) {
                    hash_file(file.to_str().unwrap()).unwrap();
                } else {
                    get_files_from_dir(file.to_string_lossy().to_string().as_str()).unwrap();
                }
            })
            .collect();

        let file_permissions: Vec<String> = folder_content
            .iter()
            .map(|&file| {
                if blob.contains(file) {
                    match file.is_executable() {
                        true => FilePermissions::Executable.value(),
                        false => FilePermissions::Regular.value(),
                    }
                } else {
                    FilePermissions::Directory.value()
                }
            })
            .collect();

        let file_type: Vec<String> = folder_content
            .iter()
            .map(|&file| match tree.contains(file) {
                true => String::from("tree"),
                false => String::from("blob"),
            })
            .collect();

        let mut file = Vec::new();
        for (index, &value) in folder_content.iter().enumerate() {
            file.push(TreeStructure::new(
                file_permissions[index].clone(),
                file_type[index].clone(),
                file_hashes[index].clone(),
                value.to_string_lossy().to_string(),
            ))
        }

        dbg!(file);

        Ok(())
    }
}

pub fn write_tree() -> Result<()> {
    let files_list = get_files_from_dir("./")?;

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
                .strip_suffix("/")
                .unwrap_or_else(|| ele)
                .to_string()
        })
        .collect();

    let mut files_list: Vec<&PathBuf> = files_list
        .iter()
        .filter(|&file| !file_names.contains(&file.to_string_lossy().to_string()))
        .collect();

    files_list.sort_by(|&a, &b| a.to_str().iter().nth(0).cmp(&b.to_str().iter().nth(0)));

    let s = FileStructure::create_hashes(files_list)?;
    dbg!(s);

    Ok(())
}

fn get_files_from_dir(dir_name: &str) -> Result<Vec<PathBuf>> {
    let path = Path::new(dir_name);
    let dir_list = fs::read_dir(path)?;
    let mut files_list = Vec::new();

    for entry in dir_list {
        let entry = entry?;
        let full_path = entry.path();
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
        };

        let file = String::from_utf8_lossy(value).to_string();
        file_names.push(file);
        i += index;
    }

    Ok(file_names)
}
