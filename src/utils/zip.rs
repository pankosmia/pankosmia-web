use std::fs::File;
use std::path::PathBuf;
use tempfile::NamedTempFile;
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};
use std::io::{Read, Write};
use crate::utils::paths::OS_SLASH;

/// Make a zip archive as a temporary file, from ingredients under the specified path, and return the temporary file path.
/// If skip_bak is true, .bak files are left out of the zip.
pub fn make_zip_file(path_to_zip: &String, skip_bak: bool) -> Result<NamedTempFile, std::io::Error> {
    // Iterate over ingredients, writing zip to temp file on the way
    let ingredient_walkdir = WalkDir::new(&path_to_zip);
    let prefix = std::path::Path::new(&path_to_zip);
    let ingredient_iterator = ingredient_walkdir.into_iter();
    let temp_zip_path = NamedTempFile::new()?;
    let mut zip = ZipWriter::new(&temp_zip_path);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o755);
    let mut buffer = Vec::new();
    for entry_result in ingredient_iterator {
        let entry = entry_result?;
        let path = entry.path();
        let name = path.strip_prefix(prefix).map_err(std::io::Error::other)?;
        let path_as_string = match name.to_str().map(str::to_owned) {
            Some(p) => p,
            None => continue,
        };
        if skip_bak && path.is_file() && path_as_string.ends_with(".bak") {
            continue;
        }
        if path.is_file() {
            // println!("file '{}'", path_as_string);
            zip.start_file(path_as_string, options)?;
            let mut f = File::open(path)?;
            f.read_to_end(&mut buffer)?;
            zip.write_all(&buffer)?;
            buffer.clear();
        } else if !name.as_os_str().is_empty() {
            // println!("dir '{}'", path_as_string);
            zip.add_directory(path_as_string, options)?;
        }
    }
    zip.finish()?;
    Ok(temp_zip_path)
}

/// Unpack the zip archive at the specified path to the specified destination. The destination directory's parent must exist.
/// depth, if present, will ignore the first n levels of subdirectory
/// If make_bak is true, an existing file that would be overwritten is first renamed to <name>.bak
pub async fn unpack_zip_file(archive_path: NamedTempFile, destination: String, only_depth: Option<usize>, make_bak: bool) -> Result<(), std::io::Error> {
    // Make zip struct
    let zip_file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(zip_file)?;
    // Iterate over archive files, ignoring bad ones
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let out_path = match file.enclosed_name() {
            Some(p) => p,
            None => continue
        };
        if !file.is_file() {
            continue;
        }
        let components: Vec<_> = out_path.components().collect();
        let trimmed_path = match only_depth {
            Some(depth) => {
                if components.len() < depth {
                    continue; // skip files shallower than requested depth
                }
                components.iter().skip(depth).fold(PathBuf::new(), |mut acc, c| {
                    acc.push(c.as_os_str());
                    acc
                })
            }
            None => out_path.clone(), // keep full path
        };
        let full_out_path = format!(
            "{}{}{}",
            destination,
            OS_SLASH,
            trimmed_path.display().to_string()
        );
        if let Some(out_path_parent) = std::path::Path::new(&full_out_path).parent() {
            if !out_path_parent.exists() {
                std::fs::create_dir_all(&out_path_parent)?;
            }
        }
        if make_bak && std::path::Path::new(&full_out_path).is_file() {
            std::fs::rename(&full_out_path, format!("{}.bak", &full_out_path))?;
        }
        let mut out_file = std::fs::File::create(&full_out_path)?;
        std::io::copy(&mut file, &mut out_file)?;
    }
    Ok(())
}