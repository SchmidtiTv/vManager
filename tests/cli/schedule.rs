use predicates::prelude::*;

use crate::support::*;

#[test]
fn schedule_rejects_a_malformed_time() {
    vmanager()
        .args(["schedule", "install", "--at", "3pm"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("HH:MM"));
}

#[cfg(not(windows))]
#[test]
fn scheduling_off_windows_explains_itself() {
    vmanager()
        .args(["schedule", "install"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Task Scheduler"));
}
