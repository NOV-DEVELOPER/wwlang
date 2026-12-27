use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use wwlang::{
    codegen::ImportedModule,
    parser::{Program, Stmt},
};

#[derive(Default)]
struct BuildConfig {
    main: Option<String>,
    name: Option<String>,
    output: Option<String>,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("wwc: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let input = PathBuf::from(
        args.next()
            .ok_or("usage: wwc <file.ww|project.wwc> [-o executable]")?,
    );
    let mut output_override = None;
    while let Some(arg) = args.next() {
        if arg == "-o" {
            output_override = Some(PathBuf::from(args.next().ok_or("-o needs a path")?));
        } else {
            return Err(format!("unknown argument {}", arg.to_string_lossy()).into());
        }
    }
    let (source_path, config) = if input.extension().is_some_and(|x| x == "wwc") {
        let text = fs::read_to_string(&input).map_err(|e| format!("{}: {e}", input.display()))?;
        let config = parse_config(&text)?;
        let main = config
            .main
            .as_ref()
            .ok_or("project file needs `main = \"path.ww\"`")?;
        let source_path = input.parent().unwrap_or(Path::new(".")).join(main);
        (source_path, Some(config))
    } else {
        (input.clone(), None)
    };
    let output = output_override
        .or_else(|| {
            config
                .as_ref()
                .and_then(|c| c.output.as_ref().map(PathBuf::from))
        })
        .unwrap_or_else(|| {
            PathBuf::from(format!(
                "{}.exe",
                config
                    .as_ref()
                    .and_then(|c| c.name.as_deref())
                    .unwrap_or("game")
            ))
        });
    let source =
        fs::read_to_string(&source_path).map_err(|e| format!("{}: {e}", source_path.display()))?;
    let tokens = wwlang::lexer::lex(&source).map_err(|e| {
        format!(
            "{}:{}:{}: {}",
            source_path.display(),
            e.span.line,
            e.span.column,
            e.message
        )
    })?;
    let ast = wwlang::parser::parse(&tokens).map_err(|e| {
        format!(
            "{}:{}:{}: {}",
            source_path.display(),
            e.span.line,
            e.span.column,
            e.message
        )
    })?;
    let project_root = source_path.parent().unwrap_or(Path::new("."));
    let modules = resolve_imports(&ast, project_root)
        .map_err(|e| format!("{}: {e}", source_path.display()))?;
    let generated = wwlang::codegen::emit_rust_with_modules(&ast, &modules).map_err(|e| {
        format!(
            "{}:{}:{}: {}",
            source_path.display(),
            e.span.line,
            e.span.column,
            e.message
        )
    })?;
    let temp = env::temp_dir().join(format!("wwc_{}.rs", std::process::id()));
    fs::write(&temp, generated)?;
    let result = Command::new("rustc")
        .arg("--edition=2021")
        .arg("-O")
        .arg(&temp)
        .arg("-o")
        .arg(&output)
        .output()?;
    let _ = fs::remove_file(&temp);
    if !result.stdout.is_empty() {
        print!("{}", String::from_utf8_lossy(&result.stdout));
    }
    if !result.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&result.stderr));
    }
    if !result.status.success() {
        return Err("native backend failed; see Rust compiler diagnostics above".into());
    }
    println!("built {}", output.display());
    Ok(())
}

fn resolve_imports(program: &Program, project_root: &Path) -> Result<Vec<ImportedModule>, String> {
    let mut result = Vec::new();
    let mut namespaces = std::collections::HashSet::new();
    for stmt in &program.statements {
        if let Stmt::Import { module, alias } = stmt {
            let namespace = alias.as_deref().unwrap_or(module);
            if !namespaces.insert(namespace.to_string()) {
                return Err(format!("duplicate import namespace '{namespace}'"));
            }
            let path = find_module(module, project_root).ok_or_else(|| format!("cannot find module '{module}'; install it with wwpm or place it in the project's modules directory"))?;
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let display_path = path.display().to_string();
            let tokens = wwlang::lexer::lex(&text).map_err(|e| {
                format!(
                    "{}:{}:{}: {}",
                    display_path, e.span.line, e.span.column, e.message
                )
            })?;
            let ast = wwlang::parser::parse(&tokens).map_err(|e| {
                format!(
                    "{}:{}:{}: {}",
                    display_path, e.span.line, e.span.column, e.message
                )
            })?;
            result.push(ImportedModule {
                namespace: namespace.to_string(),
                program: ast,
            });
        }
    }
    Ok(result)
}

fn find_module(name: &str, project_root: &Path) -> Option<PathBuf> {
    let mut roots = vec![project_root.join("modules")];
    if let Some(paths) = env::var_os("WW_MODULE_PATH") {
        roots.extend(env::split_paths(&paths));
    }
    if let Some(home) = env::var_os("WW_MODULE_HOME") {
        roots.push(PathBuf::from(home));
    } else if let Some(local) = env::var_os("LOCALAPPDATA") {
        roots.push(PathBuf::from(local).join("WW").join("modules"));
    }
    for root in roots {
        let candidates = [
            root.join(format!("{name}.ww")),
            root.join(name).join("main.ww"),
            root.join(name).join(format!("{name}.ww")),
        ];
        if let Some(path) = candidates.into_iter().find(|p| p.is_file()) {
            return Some(path);
        }
        let dir = root.join(name);
        if let Ok(entries) = fs::read_dir(dir) {
            let mut files = entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "ww"))
                .collect::<Vec<_>>();
            files.sort();
            if let Some(path) = files.into_iter().next() {
                return Some(path);
            }
        }
    }
    None
}

fn parse_config(text: &str) -> Result<BuildConfig, String> {
    let mut config = BuildConfig::default();
    for (line_no, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!(".wwc line {}: expected key = value", line_no + 1))?;
        let value = value
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .to_string();
        match key.trim() {
            "main" => config.main = Some(value),
            "name" => config.name = Some(value),
            "output" => config.output = Some(value),
            _ => {}
        }
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_project_settings_and_ignores_other_keys() {
        let c =
            parse_config("name = 'Orbit'\nmain = \"src/main.ww\"\nversion = \"0.1\"\n").unwrap();
        assert_eq!(c.name.as_deref(), Some("Orbit"));
        assert_eq!(c.main.as_deref(), Some("src/main.ww"));
    }
}
