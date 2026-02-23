use git_clone_project::{
    cat_file::cat_file_args, hash_objects::hash_objects_args, init::init, ls_tree::ls_tree_args,
    write_tree::write_tree,
};
use std::env;
use std::io::Result;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    match args[1].as_str() {
        "init" => init()?,
        "cat-file" => cat_file_args(&args[2..])?,
        "hash-object" => hash_objects_args(&args[2..])?,
        "ls-tree" => ls_tree_args(&args[2..])?,
        "write-tree" => write_tree()?,
        _ => println!("unknown command: {}", args[1]),
    };
    Ok(())
}
