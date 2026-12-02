//! Parches propios que se aplican encima del port oficial.
//!
//! Se mantienen aquí, no en un fork del port. Si el oficial cambia el contexto,
//! el parche falla y el launcher vuelve al commit anterior en vez de dejar un
//! port a medias.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub struct Patch {
    pub name: &'static str,
    pub text: &'static str,
}

pub const AMD: &[Patch] = &[Patch {
    name: "series-s.patch",
    text: include_str!("../../patches/amd/series-s.patch"),
}];

pub const NVIDIA: &[Patch] = &[
    Patch {
        name: "series-s.patch",
        text: include_str!("../../patches/nvidia/series-s.patch"),
    },
    Patch {
        name: "doctor-exec.patch",
        text: include_str!("../../patches/nvidia/doctor-exec.patch"),
    },
];

pub fn for_backend(backend: crate::detect::Backend) -> &'static [Patch] {
    match backend {
        crate::detect::Backend::Amd => AMD,
        crate::detect::Backend::Nvidia => NVIDIA,
    }
}

struct Applied {
    ok: bool,
    stderr: String,
}

fn git_apply(dir: &Path, args: &[&str], text: &str) -> Result<Applied, String> {
    let mut child = Command::new("git")
        .arg("apply")
        .args(args)
        .arg("-")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("no pude ejecutar git apply: {e}"))?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| format!("no pude escribir el parche: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git apply no terminó: {e}"))?;
    Ok(Applied {
        ok: out.status.success(),
        stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
    })
}

/// Aplica los parches de un backend. Es idempotente: si un parche ya estaba
/// aplicado, se salta.
pub fn apply(dir: &Path, patches: &[Patch]) -> Result<(), String> {
    for patch in patches {
        let check = git_apply(dir, &["--check"], patch.text)?;
        if check.ok {
            let applied = git_apply(dir, &[], patch.text)?;
            if !applied.ok {
                return Err(format!(
                    "el parche {} no se pudo aplicar: {}",
                    patch.name, applied.stderr
                ));
            }
            continue;
        }
        let reverse = git_apply(dir, &["--reverse", "--check"], patch.text)?;
        if reverse.ok {
            continue;
        }
        let detail = if check.stderr.is_empty() {
            reverse.stderr
        } else {
            check.stderr
        };
        return Err(format!(
            "el parche {} ya no aplica (el port oficial cambió): {}",
            patch.name, detail
        ));
    }
    Ok(())
}
