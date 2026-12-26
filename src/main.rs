
use sha256::try_digest;
use std::fs;

const TARGET_DIR: &str = "/Users/personal/Desktop/photos";
fn main() {
    let read_dir = fs::read_dir(TARGET_DIR);
    let read_dir = match read_dir {
        Ok(read_dir) => read_dir,
        Err(err) => panic!("Error: {}", err),
    };

    let mut counter = 0;
    for item in read_dir {
        counter += 1;
        let item = item.unwrap();
        let filename = item.file_name();
        let hash = try_digest(item.path()).unwrap();
        println!(
            "{} {}",
            hash,
            filename.to_string_lossy()
        )
    }
    if counter == 0 {
        panic!("Error: Target folder is empty, path={}", TARGET_DIR);
    }
}
