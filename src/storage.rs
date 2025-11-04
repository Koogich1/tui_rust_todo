use std::fs;

pub fn load_note_filenames() -> Vec<String> {
	let mut names = Vec::new();
	if let Ok(entries) = fs::read_dir("notes") {
			for entry in entries {
					if let Ok(entry) = entry {
							if let Some(name) = entry.file_name().to_str() {
									names.push(name.to_string());
							}
					}
			}
	}
	names
}