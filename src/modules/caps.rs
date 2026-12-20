use std::process::Command;

pub fn run_initial_caps_check() -> String {
    let script = r#"
getcap -r / 2>/dev/null
"#;
    match Command::new("sh").arg("-c").arg(script).output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(e) => format!("caps check failed: {}", e),
    }
}