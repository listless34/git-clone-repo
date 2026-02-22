use std::io::Result;

pub fn ls_tree_args(args: &[String]) -> Result<()> {
    if args.len() < 2 {
        eprintln!("Invalid command");
        return Ok(());
    };

    match args[0].as_str() {
        "--name-only" => {
            let sha = args[1].as_str();
            let length = sha.chars().count();

            if length == 40 {
                ls_tree_viewer(sha)?;
            } else {
                eprintln!("Invalid sha value");
            };
        }
        _ => eprintln!("Unknown command"),
    }

    Ok(())
}

fn ls_tree_viewer(_sha: &str) -> Result<()> {
    Ok(())
}
