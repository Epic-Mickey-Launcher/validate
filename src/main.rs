use std::{io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return Err("not enough args (input_path output_json)".into());
    }
    let input_dir = PathBuf::from(&args[1]);
    let output_json = PathBuf::from(&args[2]);
    let result = eml_validate::validate(&input_dir, true)?;
    let json = serde_json::to_string(&result)?;
    if output_json.exists() {
        std::fs::remove_file(&output_json)?;
    }
    let mut output_json_file = std::fs::File::create(output_json)?;
    output_json_file.write(json.as_bytes())?;
    Ok(())
}
