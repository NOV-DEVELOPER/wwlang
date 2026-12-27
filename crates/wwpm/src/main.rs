use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    if let Err(e) = run() {
        eprintln!("wwpm: {e}");
        std::process::exit(1);
    }
}

fn root() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("WW_MODULE_HOME") {
        return Ok(PathBuf::from(path));
    }
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("USERPROFILE"))
        .ok_or("set LOCALAPPDATA or WW_MODULE_HOME")?;
    Ok(PathBuf::from(base).join("WW").join("modules"))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let base = root()?;
    match args.as_slice() {
        [flag] if flag == "--init" || flag == "-I" => init(&base),
        [flag, url] if flag == "-S" || flag == "--install" => install(&base, url),
        [flag] if flag == "-Q" || flag == "--list" => list(&base),
        [flag, name] if flag == "-R" || flag == "--remove" => remove(&base, name),
        _ => Err("usage: wwpm --init | -S <http(s)-url> | -Q | -R <module-name>".into()),
    }
}

fn init(base: &Path) -> Result<(), String> {
    let starters = [
        ("math", include_str!("../../../stdlib/math.ww")),
        ("geometry", include_str!("../../../stdlib/geometry.ww")),
        ("random", include_str!("../../../stdlib/random.ww")),
        ("physics", include_str!("../../../stdlib/physics.ww")),
        ("animation", include_str!("../../../stdlib/animation.ww")),
        ("file", include_str!("../../../stdlib/file.ww")),
        ("os", include_str!("../../../stdlib/os.ww")),
        ("gui", include_str!("../../../stdlib/gui.ww")),
        ("audio", include_str!("../../../stdlib/audio.ww")),
        ("input", include_str!("../../../stdlib/input.ww")),
        ("time", include_str!("../../../stdlib/time.ww")),
        ("network", include_str!("../../../stdlib/network.ww")),
        ("graphics", include_str!("../../../stdlib/graphics.ww")),
        ("window", include_str!("../../../stdlib/window.ww")),
    ];
    fs::create_dir_all(base).map_err(|e| e.to_string())?;
    for (name, source) in starters {
        let dir = base.join(name);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let file = dir.join(format!("{name}.ww"));
        if file.exists() {
            println!("kept installed {name}");
        } else {
            fs::write(&file, source).map_err(|e| e.to_string())?;
            println!("installed {name}");
        }
    }
    println!("starter WW source modules are ready in {}", base.display());
    Ok(())
}

fn install(base: &Path, url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("module URL must use HTTP or HTTPS".into());
    }
    if url.split(['?', '#']).next().unwrap_or(url).ends_with('/') {
        return install_directory(base, url);
    }
    let clean_url = url
        .split('?')
        .next()
        .unwrap_or(url)
        .split('#')
        .next()
        .unwrap_or(url);
    let segment = clean_url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("");
    let stem = [".tar.gz", ".tgz", ".zip", ".tar", ".ww"]
        .iter()
        .find_map(|extension| segment.strip_suffix(extension))
        .unwrap_or(segment);
    let name = safe_name(stem);
    if name.is_empty() {
        return Err("could not derive a module name from URL".into());
    }
    fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let dest = base.join(&name);
    if dest.exists() {
        return Err(format!(
            "module '{name}' is already installed; remove it first"
        ));
    }
    fs::create_dir(&dest).map_err(|e| e.to_string())?;
    let result = (|| {
        let file_name = if segment.is_empty() {
            "module.download".to_string()
        } else {
            safe_file_name(segment)
        };
        if file_name.is_empty() {
            return Err("URL path has no usable filename".into());
        }
        let downloaded = dest.join(&file_name);
        let status = Command::new("curl.exe")
            .args([
                "--fail",
                "--location",
                "--silent",
                "--show-error",
                "--output",
            ])
            .arg(&downloaded)
            .arg(url)
            .status()
            .map_err(|e| format!("could not start curl.exe: {e}"))?;
        if !status.success() {
            return Err(format!("download failed with {status}"));
        }
        if [".zip", ".tar", ".tar.gz", ".tgz"]
            .iter()
            .any(|ext| file_name.ends_with(ext))
        {
            let status = Command::new("tar.exe")
                .arg("-xf")
                .arg(&downloaded)
                .arg("-C")
                .arg(&dest)
                .status()
                .map_err(|e| format!("could not start tar.exe: {e}"))?;
            if !status.success() {
                return Err("archive extraction failed".into());
            }
            let _ = fs::remove_file(downloaded);
        }
        fs::write(dest.join("source.url"), url).map_err(|e| e.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&dest);
    }
    result?;
    println!("installed {name} in {}", dest.display());
    println!("module search directory: {}", base.display());
    Ok(())
}

fn install_directory(base: &Path, url: &str) -> Result<(), String> {
    let listing_file = env::temp_dir().join(format!("wwpm_listing_{}.html", std::process::id()));
    let status = Command::new("curl.exe")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--output",
        ])
        .arg(&listing_file)
        .arg(url)
        .status()
        .map_err(|e| format!("could not start curl.exe: {e}"))?;
    if !status.success() {
        return Err(format!("could not fetch module directory ({status})"));
    }
    let page = fs::read_to_string(&listing_file).map_err(|e| e.to_string());
    let _ = fs::remove_file(&listing_file);
    let page = page?;
    let links = href_values(&page);
    let urls = links
        .into_iter()
        .filter(|href| {
            let path = href.split(['?', '#']).next().unwrap_or(href);
            !path.is_empty()
                && !path.starts_with('/')
                && !path.contains("..")
                && [".ww", ".zip", ".tar", ".tar.gz", ".tgz"]
                    .iter()
                    .any(|ext| path.to_ascii_lowercase().ends_with(ext))
        })
        .map(|href| format!("{}{}", url, href.replace("&amp;", "&")))
        .collect::<Vec<_>>();
    if urls.is_empty() {
        return Err("directory listing contained no .ww or supported archive files".into());
    }
    for module_url in &urls {
        install(base, module_url)?;
    }
    Ok(())
}

fn href_values(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut result = Vec::new();
    let mut cursor = 0;
    while let Some(relative) = lower[cursor..].find("href=") {
        let start = cursor + relative + 5;
        let Some(quote) = html.as_bytes().get(start).copied() else {
            break;
        };
        if quote != b'\"' && quote != b'\'' {
            cursor = start;
            continue;
        }
        let value_start = start + 1;
        let Some(end_rel) = html[value_start..]
            .as_bytes()
            .iter()
            .position(|&b| b == quote)
        else {
            break;
        };
        result.push(html[value_start..value_start + end_rel].to_string());
        cursor = value_start + end_rel + 1;
    }
    result
}

fn list(base: &Path) -> Result<(), String> {
    if !base.exists() {
        println!("no modules installed");
        return Ok(());
    }
    let mut entries = fs::read_dir(base)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .collect::<Vec<_>>();
    entries.sort_by_key(|e| e.file_name());
    if entries.is_empty() {
        println!("no modules installed");
    }
    for entry in entries {
        println!("{}", entry.file_name().to_string_lossy());
    }
    Ok(())
}

fn remove(base: &Path, name: &str) -> Result<(), String> {
    let name = safe_name(name);
    if name.is_empty() || name != name.trim_matches('.') {
        return Err("invalid module name".into());
    }
    let target = base.join(&name);
    if !target.is_dir() {
        return Err(format!("module '{name}' is not installed"));
    }
    fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
    println!("removed {name}");
    Ok(())
}

fn safe_name(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn safe_file_name(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('.')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sanitizes_module_names() {
        assert_eq!(safe_name("audio.zip"), "audio_zip");
        assert_eq!(safe_name("../../bad"), "bad");
    }
    #[test]
    fn strips_query_data_from_download_filename() {
        let url = "https://host.example/path/audio.zip?token=private";
        let path = url.split('?').next().unwrap().rsplit('/').next().unwrap();
        assert_eq!(safe_file_name(path), "audio.zip");
    }
    #[test]
    fn reads_links_from_a_directory_index() {
        let links = href_values(
            "<a href=\"../\">up</a><a href=\"math.ww\">math</a><a href='audio.zip'>audio</a>",
        );
        assert_eq!(links, vec!["../", "math.ww", "audio.zip"]);
    }
}
