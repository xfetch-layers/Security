use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

const NAMESPACE: &str = "xfetch-inventory";
const MAX_OUTPUT_BYTES: usize = 16 * 1024;

pub(super) fn ssh_keygen(operation: &str) -> Result<Command, String> {
    let name = if cfg!(windows) {
        "ssh-keygen.exe"
    } else {
        "ssh-keygen"
    };
    let executable = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .filter(|directory| directory.is_absolute())
        .map(|directory| directory.join(name))
        .find(|path| path.is_file())
        .ok_or("ssh-keygen was not found on PATH (requires OpenSSH 8.1 or newer)")?;

    // Use an absolute executable path so the report's directory cannot shadow it.
    let mut command = Command::new(executable);
    command
        .args(["-Y", operation, "-n", NAMESPACE])
        .env("SSH_ASKPASS_REQUIRE", "never")
        .env_remove("SSH_ASKPASS");
    Ok(command)
}

pub(super) fn execute(mut command: Command, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run ssh-keygen: {error}"))?;
    let mut input = child.stdin.take().expect("ssh-keygen stdin is piped");
    let stdout = child.stdout.take().expect("ssh-keygen stdout is piped");
    let stderr = child.stderr.take().expect("ssh-keygen stderr is piped");
    let (written, stdout, stderr, status) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || input.write_all(bytes));
        let output = scope.spawn(move || read_output(stdout));
        let diagnostics = scope.spawn(move || read_output(stderr));
        let status = child.wait();
        (
            writer.join().expect("ssh-keygen input writer"),
            output.join().expect("ssh-keygen output reader"),
            diagnostics.join().expect("ssh-keygen diagnostics reader"),
            status,
        )
    });
    let status = status.map_err(|error| format!("cannot finish ssh-keygen: {error}"))?;
    if !status.success() {
        let diagnostic =
            stderr.map_err(|error| format!("cannot read ssh-keygen diagnostic: {error}"))?;
        let diagnostic = String::from_utf8_lossy(&diagnostic);
        return Err(format!(
            "inventory signature operation failed ({status}): {}",
            diagnostic.trim()
        ));
    }
    written.map_err(|error| format!("cannot pass inventory to ssh-keygen: {error}"))?;
    stdout.map_err(|error| format!("cannot read ssh-keygen output: {error}"))
}

fn read_output(mut reader: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(MAX_OUTPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    // Drain excess output so a child blocked on a full pipe can still exit.
    io::copy(&mut reader, &mut io::sink())?;
    if bytes.len() > MAX_OUTPUT_BYTES {
        return Err(io::Error::other("output exceeds 16 KiB"));
    }
    Ok(bytes)
}

pub(super) fn absolute(path: &std::path::Path) -> Result<PathBuf, String> {
    std::path::absolute(path).map_err(|error| format!("invalid path {}: {error}", path.display()))
}
