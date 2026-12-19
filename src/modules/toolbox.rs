use std::process::Command;

pub fn run_initial_toolbox_check() -> String {
    let script = r#"
for t in gcc cc g++ clang make cmake python3 python perl ruby git wget curl nc ncat socat busybox bash sh tar base64 awk sed sudo su openssl xxd; do
  if command -v "$t" >/dev/null 2>&1; then
    echo "$t: yes"
  else
    echo "$t: no"
  fi
done
"#;
    match Command::new("sh").arg("-c").arg(script).output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(e) => format!("toolbox check failed: {}", e),
    }
}
