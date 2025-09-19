use std::fs;
use std::io::Error;
use std::path::Path;

pub fn load_template(path: &str) -> Result<String, Error> {
    let template_path = Path::new(path);
    if template_path.exists() {
        fs::read_to_string(template_path)
    } else {
        Err(Error::new(std::io::ErrorKind::NotFound, "Template not found"))
    }
}

pub fn save_output(content: &str, path: &str) -> Result<(), Error> {
    fs::write(path, content)
}