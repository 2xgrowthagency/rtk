use rusqlite::Connection;
use std::process::Command;

fn check_gain(flag: &str, limit: usize) {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("history.db");
    let mut gain = Command::new(env!("CARGO_BIN_EXE_rtk"));
    gain.current_dir(dir.path())
        .env("HOME", dir.path())
        .env("RTK_DB_PATH", &db)
        .env("RTK_TELEMETRY_DISABLED", "1")
        .args(["gain", flag]);
    // Let the CLI initialize its own schema.
    assert!(gain.output().unwrap().status.success());
    let conn = Connection::open(db).unwrap();
    let prefix = "x".repeat(limit - 4);
    let command = format!("{prefix}😀tail");
    if flag == "--history" {
        conn.execute(
            "INSERT INTO commands (timestamp, original_cmd, rtk_cmd, input_tokens,
             output_tokens, saved_tokens, savings_pct)
             VALUES ('2025-01-01T00:00:00Z', ?1, ?1, 10, 5, 5, 50)",
            [&command],
        )
        .unwrap();
    } else {
        conn.execute(
            "INSERT INTO parse_failures (timestamp, raw_command, error_message)
             VALUES ('2025-01-01T00:00:00Z', ?1, 'parse error')",
            [&command],
        )
        .unwrap();
    }
    let output = gain.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(&format!("{prefix}...")), "{stdout}");
}

#[test]
fn history_unicode_truncation() {
    check_gain("--history", 25);
}

#[test]
fn top_failures_unicode_truncation() {
    check_gain("--failures", 50);
}

#[test]
fn recent_failures_unicode_truncation() {
    check_gain("--failures", 40);
}
