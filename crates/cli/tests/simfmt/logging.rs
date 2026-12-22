use std::path::Path;

use crate::simfmt_with_extra;

#[test]
fn logs_go_to_stderr_and_leave_stdout_identical() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/source/various/comment_trivia.simf");
    let args = ["--emit", "stdout", input.to_str().unwrap()];

    let (_, plain_stdout, plain_stderr) = simfmt_with_extra(&args, None, &[]);
    let (status, stdout, stderr) = simfmt_with_extra(&args, None, &[("SIMFMT_LOG", "debug")]);

    assert!(status.success());
    assert!(plain_stderr.is_empty(), "{plain_stderr}");
    assert_eq!(stdout, plain_stdout);

    for message in [
        "config file resolved",
        "effective config",
        "parsed",
        "rendered",
        "emitted",
    ] {
        assert!(stderr.contains(message), "`{message}` is not in the log:\n{stderr}");
    }
}
