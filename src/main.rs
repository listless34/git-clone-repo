use git_clone_project::{
    cat_file::cat_file_args, hash_objects::hash_objects_args, init::init, ls_tree::ls_tree_args,
    write_tree::write_tree,
};
use std::env;
use std::io::{Error, ErrorKind, Result};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        return Err(Error::new(ErrorKind::InvalidInput, "No command provided"));
    }

    match args[1].as_str() {
        "init" => init()?,
        "cat-file" => cat_file_args(&args[2..])?,
        "hash-object" => hash_objects_args(&args[2..])?,
        "ls-tree" => ls_tree_args(&args[2..])?,
        "write-tree" => {
            let cwd = env::current_dir()?;
            let path = cwd
                .to_str()
                .ok_or_else(|| Error::new(ErrorKind::InvalidData, "Invalid UTF-8 path"))?;
            let sha = write_tree(path)?;
            println!("{sha}");
        }
        _ => println!("unknown command: {}", args[1]),
    };

    Ok(())
}
