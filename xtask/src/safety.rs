use std::fs;
use std::path::{Path, PathBuf};

/// API Win32 vietate nel codice sorgente (hook, iniezione, lettura/scrittura memoria, avvio processi).
const FORBIDDEN_SYMBOLS: &[&str] = &[
    "SetWindowsHookEx",
    "CallNextHookEx",
    "WriteProcessMemory",
    "ReadProcessMemory",
    "CreateRemoteThread",
    "VirtualAllocEx",
    "VirtualProtectEx",
    "QueueUserAPC",
    "SetThreadContext",
    "NtCreateThreadEx",
    "PROCESS_VM_",
    "CreateProcessA",
    "CreateProcessW",
    "CreateProcessAsUserW",
    "WinExec",
];

/// `ShellExecuteW` è ammesso solo per apertura cartelle/URL documentati tramite verbo "open".
const SHELL_EXECUTE_ALLOWED_FILES: &[&str] = &[
    "src/platform/windows/autostart.rs",
    "src/platform/windows/updater.rs",
];

/// Estensioni di linguaggi di scripting vietati nel repository.
const FORBIDDEN_EXTENSIONS: &[&str] = &[
    "js", "mjs", "cjs", "jsx", "ts", "tsx", "py", "pyw", "ps1", "psm1", "sh", "bash", "bat", "cmd",
    "vbs",
];

const SKIPPED_DIRS: &[&str] = &[".git", "target", "dist", "node_modules"];

/// Rimuove commenti e letterali stringa/carattere dal sorgente Rust, preservando gli a-capo
/// per mantenere numeri di riga coerenti. Serve a evitare falsi positivi su documentazione,
/// messaggi e stringhe di interfaccia.
pub fn strip_rust_comments_and_strings(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'\n' {
                    out.push('\n');
                    i += 1;
                } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        // Raw string: r"..." / r#"..."# / br#"..."# / cr#"..."#
        let raw_prefix = if b == b'r' {
            Some(1usize)
        } else if (b == b'b' || b == b'c')
            && i + 1 < bytes.len()
            && bytes[i + 1] == b'r'
            && (i == 0 || !is_ident_byte(bytes[i - 1]))
        {
            Some(2usize)
        } else {
            None
        };
        if let Some(prefix_len) = raw_prefix
            && (i == 0 || !is_ident_byte(bytes[i - 1]))
        {
            let mut j = i + prefix_len;
            let mut hashes = 0usize;
            while j < bytes.len() && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'"' {
                j += 1;
                out.push(' ');
                while j < bytes.len() {
                    if bytes[j] == b'"' {
                        let mut k = j + 1;
                        let mut closing = 0usize;
                        while k < bytes.len() && closing < hashes && bytes[k] == b'#' {
                            closing += 1;
                            k += 1;
                        }
                        if closing == hashes {
                            j = k;
                            break;
                        }
                    }
                    if bytes[j] == b'\n' {
                        out.push('\n');
                    }
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if b == b'"' {
            i += 1;
            out.push(' ');
            while i < bytes.len() {
                let c = bytes[i];
                if c == b'\\' && i + 1 < bytes.len() {
                    if bytes[i + 1] == b'\n' {
                        out.push('\n');
                    }
                    i += 2;
                    continue;
                }
                if c == b'"' {
                    i += 1;
                    break;
                }
                if c == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            continue;
        }
        if b == b'\'' {
            // Letterale carattere: '\n', '\x41', 'a'; altrimenti lifetime ('a).
            let is_char_literal = if i + 2 < bytes.len() && bytes[i + 1] == b'\\' {
                let mut j = i + 2;
                while j < bytes.len() && j < i + 10 && bytes[j] != b'\'' && bytes[j] != b'\n' {
                    j += 1;
                }
                j < bytes.len() && bytes[j] == b'\''
            } else {
                i + 2 < bytes.len() && bytes[i + 2] == b'\'' && bytes[i + 1] != b'\n'
            };
            if is_char_literal {
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] != b'\'' {
                    j += 1;
                }
                out.push(' ');
                i = (j + 1).min(bytes.len());
                continue;
            }
        }
        let ch = source[i..].chars().next().unwrap_or('\u{FFFD}');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn sanitize_line_numbers(code: &str) -> Vec<(usize, &str)> {
    code.lines().enumerate().map(|(i, l)| (i + 1, l)).collect()
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("Lettura cartella {} fallita: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("Lettura voce in {} fallita: {e}", dir.display()))?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if SKIPPED_DIRS.contains(&name.as_str()) {
                continue;
            }
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Esegue i controlli di sicurezza statici sul repository.
pub fn run_safety_check(repo: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    collect_files(repo, &mut files)?;
    files.sort();

    let mut violations: Vec<String> = Vec::new();
    let mut rust_files_scanned = 0usize;
    let mut files_scanned = 0usize;

    for path in &files {
        let rel = path
            .strip_prefix(repo)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();

        if FORBIDDEN_EXTENSIONS.contains(&ext.as_str()) {
            violations.push(format!(
                "{rel}: linguaggio di scripting vietato (estensione .{ext})"
            ));
            continue;
        }
        files_scanned += 1;
        if ext != "rs" {
            continue;
        }
        rust_files_scanned += 1;
        let source = fs::read_to_string(path).map_err(|e| format!("Lettura {rel} fallita: {e}"))?;
        let stripped = strip_rust_comments_and_strings(&source);
        let lines = sanitize_line_numbers(&stripped);

        for symbol in FORBIDDEN_SYMBOLS {
            for (line_no, line) in &lines {
                if line.contains(symbol) {
                    violations.push(format!("{rel}:{line_no}: simbolo Win32 vietato `{symbol}`"));
                }
            }
        }
        for (line_no, line) in &lines {
            if line.contains("ShellExecuteW")
                && !SHELL_EXECUTE_ALLOWED_FILES.contains(&rel.as_str())
            {
                violations.push(format!(
                    "{rel}:{line_no}: `ShellExecuteW` consentito solo in {}",
                    SHELL_EXECUTE_ALLOWED_FILES.join(", ")
                ));
            }
        }
    }

    if violations.is_empty() {
        println!(
            "Safety check superato: {rust_files_scanned} file Rust e {files_scanned} file totali verificati, nessuno script vietato o API Win32 non consentita."
        );
        Ok(())
    } else {
        Err(format!(
            "Safety check fallito ({} violazioni):\n- {}",
            violations.len(),
            violations.join("\n- ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_ignores_comments_and_strings_but_keeps_code() {
        let src = r##"
// SetWindowsHookEx in commento
/* WriteProcessMemory in blocco */
let msg = "CreateRemoteThread in stringa";
let raw = r#"CallNextHookEx raw"#;
let code = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION);
let ch = '"';
let lifetime: &'static str = "ok";
"##;
        let stripped = strip_rust_comments_and_strings(src);
        assert!(!stripped.contains("SetWindowsHookEx"));
        assert!(!stripped.contains("WriteProcessMemory"));
        assert!(!stripped.contains("CreateRemoteThread"));
        assert!(!stripped.contains("CallNextHookEx"));
        assert!(stripped.contains("OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)"));
        assert!(stripped.contains("&'static str"));
        assert_eq!(src.lines().count(), stripped.lines().count());
    }

    #[test]
    fn test_safety_check_repository_passes() {
        run_safety_check(&crate::repo_root()).expect("safety check sul repository deve passare");
    }
}
