//! Ejecución de los scripts del port con la salida en vivo.
//!
//! stdout y stderr se mezclan en el mismo flujo: git y wine escriben lo
//! importante en stderr y queremos verlo en el log del lanzador.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc;

/// Ejecuta `program args...` en `dir`, llamando a `on_line` por cada línea.
pub fn run_streamed<F>(
    dir: &Path,
    program: &str,
    args: &[&str],
    on_line: F,
) -> std::io::Result<ExitStatus>
where
    F: FnMut(&str),
{
    run_streamed_env(dir, program, args, &[], on_line)
}

/// Igual que [`run_streamed`], con variables de entorno extra.
pub fn run_streamed_env<F>(
    dir: &Path,
    program: &str,
    args: &[&str],
    envs: &[(&str, &str)],
    mut on_line: F,
) -> std::io::Result<ExitStatus>
where
    F: FnMut(&str),
{
    let mut child = Command::new(program)
        .args(args)
        .envs(envs.iter().copied())
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let (tx, rx) = mpsc::channel::<String>();
    for pipe in [
        child.stdout.take().map(Streams::Out),
        child.stderr.take().map(Streams::Err),
    ]
    .into_iter()
    .flatten()
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let reader: Box<dyn std::io::Read + Send> = match pipe {
                Streams::Out(pipe) => Box::new(pipe),
                Streams::Err(pipe) => Box::new(pipe),
            };
            for line in BufReader::new(reader).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    drop(tx);

    for line in rx {
        on_line(&line);
    }
    child.wait()
}

enum Streams {
    Out(std::process::ChildStdout),
    Err(std::process::ChildStderr),
}

/// Ejecuta un comando y devuelve (éxito, stdout) sin mostrarlo.
pub fn capture(dir: &Path, program: &str, args: &[&str]) -> std::io::Result<(bool, String)> {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
    ))
}

/// true si el repo ya está clonado.
pub fn looks_installed(port_dir: &Path) -> bool {
    port_dir.join("setup.sh").is_file() && port_dir.join("run.sh").is_file()
}

/// true si el build ya produjo `victory.exe`.
pub fn has_binary(port_dir: &Path) -> bool {
    port_dir
        .join("target/x86_64-pc-windows-msvc/release/victory.exe")
        .is_file()
}
