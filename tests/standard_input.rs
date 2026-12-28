//! Standard input is read to its real end: a pause in a nonblocking stream is
//! not the end, and a failed read is an error. Both engines agree.
#![cfg(unix)]
use std::fs::File;
use std::io::Write;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::Duration;

const PROGRAMS: [(&str, &str); 4] = [
    ("all", "main = () | read-all | string.length | echo\n"),
    ("lines", "main = () | read-lines | length | echo\n"),
    (
        "fold",
        "main = 0 | fold-lines (curry (.0 | add 1)) | echo\n",
    ),
    ("secret", "main = () | term.read-secret | echo\n"),
];

/// Commands that run a program in the interpreter and as native code.
fn engines(directory: &Path, name: &str, text: &str) -> [Command; 2] {
    let compiler = env!("CARGO_BIN_EXE_fwp");
    let source = directory.join(format!("{name}.fwp"));
    std::fs::write(&source, text).unwrap();
    let executable = directory.join(name);
    let built = Command::new(compiler)
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let mut interpreted = Command::new(compiler);
    interpreted.args(["run", "--interp"]).arg(&source);
    [interpreted, Command::new(executable)]
}

/// Run with a nonblocking input that pauses between the pieces, also in the
/// middle of a line.
fn paused(command: &mut Command, pieces: &[&[u8]]) -> Output {
    let (mut writer, reader) = UnixStream::pair().unwrap();
    reader.set_nonblocking(true).unwrap();
    let child = command
        .stdin(Stdio::from(OwnedFd::from(reader)))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    for piece in pieces {
        std::thread::sleep(Duration::from_millis(100));
        writer.write_all(piece).unwrap();
    }
    std::thread::sleep(Duration::from_millis(100));
    drop(writer);
    child.wait_with_output().unwrap()
}

#[test]
fn a_pause_is_not_the_end_of_input() {
    let directory = fwp::cgen::TempDir::new("standard-input").unwrap();
    let pieces: [&[u8]; 3] = [b"one\ntw", b"o\nthree\n", b"four"];
    let expected = ["18\n", "4\n", "4\n", "Some \"one\"\n"];
    for ((name, text), expected) in PROGRAMS.iter().zip(expected) {
        for mut command in engines(directory.path(), name, text) {
            let output = paused(&mut command, &pieces);
            assert!(output.status.success(), "{command:?}: {output:?}");
            assert_eq!(output.stdout, expected.as_bytes(), "{command:?}");
        }
    }
}

#[test]
fn a_failed_read_is_a_trap() {
    let directory = fwp::cgen::TempDir::new("standard-input").unwrap();
    for (name, text) in PROGRAMS {
        for mut command in engines(directory.path(), name, text) {
            // Opening a directory succeeds; reading it does not.
            let output = command
                .stdin(File::open(directory.path()).unwrap())
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(101), "{command:?}: {output:?}");
            assert_eq!(output.stdout, b"", "{command:?}");
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                "fwp: trap: cannot read standard input\n",
                "{command:?}"
            );
        }
    }
}
