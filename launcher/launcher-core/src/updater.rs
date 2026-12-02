//! Actualizador: compara con el repo oficial, decide qué recompilar y aplica el
//! cambio con rollback.
//!
//! Reglas (documento de plan, fase 3):
//! - `run.sh`, `env.sh`, `config/`, `tools/` → sólo checkout.
//! - `setup.sh`, `patches/`, refs fijadas → `setup.sh` (las marcas de `deps/`
//!   evitan recompilar lo que no cambió).
//! - `crates/victory-*` → además, ofrecer `run.sh warm`.
//! - `gui/` → recompilar el lanzador y sustituir el binario de forma atómica.

use std::path::{Path, PathBuf};

use crate::runner::capture;

/// Ref que se sigue: primero el remoto del fork, luego el de upstream.
const REMOTES: &[&str] = &["upstream", "origin"];

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Plan {
    pub rebuild: bool,
    pub rebuild_mesa: bool,
    pub warm: bool,
    pub launcher: bool,
    pub notes: Vec<String>,
}

impl Plan {
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.launcher {
            parts.push("recompilar el lanzador".to_string());
        }
        if self.rebuild_mesa {
            parts.push("recompilar Mesa/RADV (20-40 min)".to_string());
        } else if self.rebuild {
            parts.push("recompilar el port".to_string());
        }
        if self.warm {
            parts.push("conviene rehacer la caché de pipelines (warm)".to_string());
        }
        if parts.is_empty() {
            parts.push("sólo actualizar los scripts (rápido)".to_string());
        }
        parts.join(" · ")
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Info {
    pub current: String,
    pub target: String,
    pub commits: Vec<String>,
    pub files: Vec<String>,
    pub plan: Plan,
}

/// Busca actualizaciones. `Ok(None)` = ya está al día.
///
/// Falla si el árbol tiene cambios en archivos versionados (el update haría un
/// rebase encima) o si no hay red.
pub fn check(dir: &Path) -> Result<Option<Info>, String> {
    let (ok, current) = capture(dir, "git", &["rev-parse", "--short", "HEAD"])
        .map_err(|e| format!("git no está disponible: {e}"))?;
    if !ok {
        return Err(format!("{} no es un repositorio git", dir.display()));
    }
    let current = current.trim().to_string();

    let (_, status) = capture(
        dir,
        "git",
        &["status", "--porcelain", "--untracked-files=no"],
    )
    .map_err(|e| e.to_string())?;
    let dirty: Vec<&str> = status.lines().filter(|l| !l.trim().is_empty()).collect();
    if !dirty.is_empty() {
        return Err(format!(
            "hay cambios locales en archivos versionados; guárdalos o descártalos antes de actualizar:\n{}",
            dirty.join("\n")
        ));
    }

    let (remote, target_ref) = pick_remote(dir)?;

    let fetch = std::process::Command::new("timeout")
        .args(["30", "git", "fetch", "--quiet", &remote])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("no pude ejecutar git fetch: {e}"))?;
    if !fetch.status.success() {
        return Err("no pude contactar con GitHub (sin red o sin permisos)".to_string());
    }

    let (ok, target) =
        capture(dir, "git", &["rev-parse", "--short", &target_ref]).map_err(|e| e.to_string())?;
    if !ok {
        return Err(format!("no encuentro {target_ref}"));
    }
    let target = target.trim().to_string();
    if target == current {
        return Ok(None);
    }

    let (_, log) = capture(
        dir,
        "git",
        &[
            "log",
            "--oneline",
            "--no-decorate",
            "-n",
            "40",
            &format!("{current}..{target}"),
        ],
    )
    .map_err(|e| e.to_string())?;
    let commits: Vec<String> = log.lines().map(|l| l.to_string()).collect();

    let (_, diff) = capture(
        dir,
        "git",
        &["diff", "--name-only", &format!("{current}..{target}")],
    )
    .map_err(|e| e.to_string())?;
    let files: Vec<String> = diff.lines().map(|l| l.to_string()).collect();

    let plan = plan_for(dir, &files, &current, &target);
    Ok(Some(Info {
        current,
        target,
        commits,
        files,
        plan,
    }))
}

fn pick_remote(dir: &Path) -> Result<(String, String), String> {
    let (_, remotes) = capture(dir, "git", &["remote"]).map_err(|e| e.to_string())?;
    let remotes: Vec<&str> = remotes.lines().map(|l| l.trim()).collect();
    for candidate in REMOTES {
        if remotes.contains(candidate) {
            return Ok((candidate.to_string(), format!("{candidate}/main")));
        }
    }
    Err("no hay remoto 'upstream' ni 'origin' configurado".to_string())
}

fn plan_for(dir: &Path, files: &[String], current: &str, target: &str) -> Plan {
    let mut plan = Plan::default();
    for file in files {
        if file.starts_with("gui/") {
            plan.launcher = true;
        }
        if file.starts_with("patches/mesa") {
            plan.rebuild = true;
            plan.rebuild_mesa = true;
        }
        if file.starts_with("patches/") || file == "setup.sh" {
            plan.rebuild = true;
        }
        if file.starts_with("crates/victory-shader")
            || file.starts_with("crates/victory-pipeline")
            || file.starts_with("crates/victory-gpu")
            || file.starts_with("crates/victory-hle")
        {
            plan.warm = true;
            plan.notes
                .push(format!("{file}: cambia la traducción de shaders/recursos"));
        }
        if file == "run.sh"
            || file == "env.sh"
            || file.starts_with("config/")
            || file.starts_with("tools/")
        {
            plan.notes
                .push(format!("{file}: script, no requiere compilar"));
        }
    }

    // Si cambian las versiones fijadas en setup.sh, se recompila Mesa.
    if files.iter().any(|f| f == "setup.sh") {
        let range = format!("{current}..{target}");
        if let Ok((true, diff)) = capture(dir, "git", &["diff", "-U0", &range, "--", "setup.sh"]) {
            let pins_changed = diff.lines().any(|l| {
                (l.starts_with('+') || l.starts_with('-'))
                    && (l.contains("MESA=") || l.contains("mesa-2"))
            });
            if pins_changed {
                plan.rebuild_mesa = true;
            }
        }
    }
    plan
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct ApplyOptions {
    /// Aceptar recompilar (si es false, un plan con rebuild se rechaza).
    pub rebuild: bool,
    /// Ejecutar `run.sh warm` después.
    pub warm: bool,
}

/// Aplica la actualización. Devuelve el commit final o revierte al de partida.
pub fn apply(
    dir: &Path,
    info: &Info,
    opts: ApplyOptions,
    sink: &dyn Fn(String),
) -> Result<String, String> {
    if info.plan.rebuild && !opts.rebuild {
        return Err("la actualización requiere recompilar: confirma y reintenta".to_string());
    }
    let previous = info.current.clone();
    sink(format!(
        "==> actualizando {} -> {}",
        info.current, info.target
    ));

    let (remote, _) = pick_remote(dir)?;
    let target_ref = format!("{remote}/main");

    // Rebase sobre el remoto: conserva los commits del fork (la GUI).
    let status = crate::runner::run_streamed(dir, "git", &["rebase", &target_ref], |line| {
        sink(line.to_string())
    })
    .map_err(|e| format!("no pude ejecutar git rebase: {e}"))?;
    if !status.success() {
        let _ = crate::runner::run_streamed(dir, "git", &["rebase", "--abort"], |_| {});
        return Err("el rebase tuvo conflictos; se ha revertido".to_string());
    }

    if info.plan.rebuild {
        sink("==> compilando (setup.sh)".to_string());
        let status = crate::runner::run_streamed_env(
            dir,
            "./setup.sh",
            &[],
            &[("XWIN_ACCEPT_LICENSE", "true"), ("ACCEPT_MS_LICENSE", "1")],
            |line| sink(line.to_string()),
        )
        .map_err(|e| format!("no pude ejecutar setup.sh: {e}"))?;
        if !status.success() {
            rollback(dir, &previous, sink);
            return Err(format!(
                "setup.sh falló; se ha vuelto al commit {previous} (revisa deps/*.log)"
            ));
        }
    }

    if info.plan.launcher {
        sink("==> recompilando el lanzador".to_string());
        if let Err(err) = rebuild_launcher(dir, sink) {
            rollback(dir, &previous, sink);
            return Err(err);
        }
    }

    if opts.warm && info.plan.warm {
        sink("==> rehaciendo la caché de pipelines (run.sh warm)".to_string());
        let status = crate::runner::run_streamed(dir, "./run.sh", &["warm", "--used"], |line| {
            sink(line.to_string())
        })
        .map_err(|e| format!("no pude ejecutar run.sh warm: {e}"))?;
        if !status.success() {
            sink("aviso: run.sh warm falló; la caché se rehará al jugar".to_string());
        }
    }

    let (_, commit) = capture(dir, "git", &["rev-parse", "--short", "HEAD"])
        .map_err(|e| format!("no pude leer el commit final: {e}"))?;
    let commit = commit.trim().to_string();
    sink(format!("==> actualizado a {commit}"));
    Ok(commit)
}

fn rollback(dir: &Path, previous: &str, sink: &dyn Fn(String)) {
    sink(format!("==> revirtiendo a {previous}"));
    let _ = crate::runner::run_streamed(dir, "git", &["reset", "--hard", previous], |line| {
        sink(line.to_string())
    });
}

/// Recompila el lanzador a un directorio aparte y sustituye el binario en marcha.
fn rebuild_launcher(dir: &Path, sink: &dyn Fn(String)) -> Result<(), String> {
    let gui = dir.join("gui");
    if !gui.is_dir() {
        return Ok(());
    }
    let target_dir = gui.join("target/selfupdate");
    let status = crate::runner::run_streamed(
        &gui,
        "cargo",
        &[
            "build",
            "--release",
            "-p",
            "victory-launcher",
            "--target",
            "x86_64-unknown-linux-gnu",
            "--target-dir",
            "target/selfupdate",
        ],
        |line| sink(line.to_string()),
    )
    .map_err(|e| format!("no pude ejecutar cargo: {e}"))?;
    if !status.success() {
        return Err("la recompilación del lanzador falló; se ha vuelto atrás".to_string());
    }

    let built = target_dir.join("x86_64-unknown-linux-gnu/release/victory-launcher");
    let live = gui.join("target/x86_64-unknown-linux-gnu/release/victory-launcher");
    if !built.is_file() {
        return Err("cargo no dejó el binario esperado".to_string());
    }
    if let Some(parent) = live.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let staged = staged_path(&live);
    std::fs::copy(&built, &staged).map_err(|e| format!("no pude copiar el binario: {e}"))?;
    if live.exists() {
        let previous = live.with_extension("old");
        let _ = std::fs::remove_file(&previous);
        std::fs::rename(&live, &previous)
            .map_err(|e| format!("no pude apartar el binario: {e}"))?;
    }
    std::fs::rename(&staged, &live).map_err(|e| format!("no pude instalar el binario: {e}"))?;
    sink(format!("==> lanzador recompilado en {}", live.display()));
    Ok(())
}

fn staged_path(live: &Path) -> PathBuf {
    let mut name = live.file_name().unwrap_or_default().to_os_string();
    name.push(".new");
    live.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_classifies_paths() {
        let files = vec![
            "run.sh".to_string(),
            "crates/victory-gpu/src/host.rs".to_string(),
            "gui/launcher-core/src/dump.rs".to_string(),
        ];
        let plan = plan_for(Path::new("/"), &files, "aaa", "bbb");
        assert!(plan.warm);
        assert!(plan.launcher);
        assert!(!plan.rebuild);
        assert!(plan.summary().contains("pipelines"));
    }

    #[test]
    fn plan_marks_rebuild_for_patches() {
        let files = vec!["patches/vkd3d.patch".to_string()];
        let plan = plan_for(Path::new("/"), &files, "aaa", "bbb");
        assert!(plan.rebuild);
        assert!(!plan.rebuild_mesa);
    }
}
