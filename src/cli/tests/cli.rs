use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn 帮助里看得到领域资产命令() {
    Command::cargo_bin("qtadmin")
        .unwrap()
        .args(["domain", "asset", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("maintain"));
}

#[test]
fn 维护命令暴露契约与试运行开关() {
    Command::cargo_bin("qtadmin")
        .unwrap()
        .args(["domain", "asset", "maintain", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--rules"))
        .stdout(predicate::str::contains("--check"))
        .stdout(predicate::str::contains("--dry-run"))
        .stdout(predicate::str::contains("--json"));
}

#[test]
fn 起点走不到时报错而不是空计划() {
    Command::cargo_bin("qtadmin")
        .unwrap()
        .args([
            "domain",
            "asset",
            "maintain",
            "--root",
            "/this/path/does/not/exist/qtadmin",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("走不到"));
}

#[test]
fn 骨架叶子仍按原样输出() {
    Command::cargo_bin("qtadmin")
        .unwrap()
        .args(["domain", "data"])
        .assert()
        .success()
        .stdout(predicate::str::contains("domain/data：结构已挂"));
}
