#[allow(unused_imports)]
use std::io::{self, Write};
use std::path::PathBuf;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn main() {

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        let command = command.trim();

        let mut parts = command.split_whitespace();
        let program = parts.next().unwrap_or("");
        let args: Vec<&str> = parts.collect();

        match program {
            "exit" => break,
            "echo" => println!("{}", args.join(" ")),
            "type" => {
                let Some(&name) = args.first() else {
                    eprintln!("type: missing argument");
                    continue;
                };
                match name {
                    "exit" | "echo" | "type" => println!("{} is a shell builtin", name),
                    _ => {
                        if let Some(path) = find_in_path(name) {
                            println!("{} is {}", name, path.display());
                        } else {
                            println!("{}: not found", name);
                        }
                    }
                }
            },
            _ => println!("{}: command not found", command),
        }
    }

    fn find_in_path(command: &str) -> Option<PathBuf> {
        let paths = env::var_os("PATH")?;
        for dir in env::split_paths(&paths) {
            let full_path = dir.join(command);
            if let Ok(meta) = fs::metadata(&full_path) { // returns Result<Metadata, Error>, Ok means the file exists
                let perms = meta.permissions();
                let mode = perms.mode();
                if meta.is_file() && mode &  0o111 != 0 {
                    return Some(full_path);
                }
            }
        }

        None
    }
    
}
