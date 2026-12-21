#![allow(unused_parens)]
#![allow(unused_must_use)]
use std::process::Command;

pub fn run_initial_sudo() -> String {
    let mut result = String::new();

    // 1) sudo version
    match Command::new("sudo").arg("--version").output() {
        Ok(o) => {
            let out = String::from_utf8_lossy(&o.stdout);
            let first = out.lines().next().unwrap_or("").trim();
            result.push_str("[version]\n");
            if first.is_empty() {
                result.push_str("(unknown)\n");
            } else {
                result.push_str(first);
                result.push('\n');
            }
        }
        Err(_) => {
            result.push_str("[version]\nsudo not found\n");
        }
    }

    // 2) sudo -l (stderr captured, non-interactive)
    match Command::new("sh").arg("-c").arg("sudo -n -l 2>&1").output() {
        Ok(o) => {
            let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
            result.push_str("\n[sudo -l]\n");
            if out.is_empty() {
                result.push_str("(no output)\n");
            } else {
                result.push_str(&out);
                result.push('\n');
            }
        }
        Err(e) => {
            result.push_str(&format!("\n[sudo -l]\n(failed: {})\n", e));
        }
    }

    result.trim_end().to_string()
}