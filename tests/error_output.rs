use std::process::Command;

#[test]
fn errors_do_not_print_full_usage_text() {
    let output = Command::new(env!("CARGO_BIN_EXE_patchsplit"))
        .arg("--unknown-option")
        .env("PATCHSPLIT_LANGUAGE", "C")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error: unknown option --unknown-option"), "{stderr}");
    assert!(!stderr.contains("Usage:"), "{stderr}");
}

#[test]
fn help_flag_prints_usage_text() {
    let output = Command::new(env!("CARGO_BIN_EXE_patchsplit"))
        .arg("--help")
        .env("PATCHSPLIT_LANGUAGE", "C")
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage:"), "{stdout}");
}
