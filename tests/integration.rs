use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("flow_clean_mesh")
        .unwrap()
        .assert()
        .success();
}