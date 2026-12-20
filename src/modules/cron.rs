use std::process::Command;

pub fn run_initial_cron_check() -> String {
    let script = r#"
echo "--- cron files ---"
ls -la /etc/cron* 2>/dev/null
echo "--- writable cron/systemd files ---"
find /etc/cron* /var/spool/cron /etc/systemd/system -writable -type f 2>/dev/null
echo "--- systemd timers ---"
systemctl list-timers --all 2>/dev/null | head -n 30
"#;
    match Command::new("sh").arg("-c").arg(script).output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(e) => format!("cron check failed: {}", e),
    }
}