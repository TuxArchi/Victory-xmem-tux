//! Actualizador contra un repositorio de prueba local (sin red).

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?} falló en {}", dir.display());
}

#[test]
fn detects_and_applies_script_only_update() {
    let base = std::env::temp_dir().join(format!("victory-upd-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let work = base.join("work");
    let remote = base.join("remote.git");
    std::fs::create_dir_all(&work).unwrap();

    git(&base, &["init", "-q", "--bare", remote.to_str().unwrap()]);

    git(&work, &["init", "-q"]);
    std::fs::write(work.join("setup.sh"), "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::write(work.join("run.sh"), "#!/bin/sh\nexit 0\n").unwrap();
    git(&work, &["add", "."]);
    git(&work, &["commit", "-qm", "uno"]);
    git(&work, &["branch", "-M", "main"]);
    git(
        &work,
        &["remote", "add", "upstream", remote.to_str().unwrap()],
    );
    git(&work, &["push", "-q", "upstream", "main"]);

    let other = base.join("other");
    git(
        &base,
        &[
            "clone",
            "-q",
            remote.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    // El remoto se creó sin rama por defecto (HEAD no apunta a main): se
    // fuerza main para no depender de init.defaultBranch del sistema.
    git(&other, &["checkout", "-q", "-B", "main", "origin/main"]);
    std::fs::write(other.join("run.sh"), "#!/bin/sh\necho v2\nexit 0\n").unwrap();
    git(&other, &["add", "."]);
    git(&other, &["commit", "-qm", "dos: cambia run.sh"]);
    git(&other, &["push", "-q", "origin", "main"]);

    let info = launcher_core::updater::check(&work)
        .expect("check")
        .expect("debería haber actualización");
    assert!(!info.plan.rebuild, "un cambio en run.sh no recompila");
    assert!(
        info.commits.iter().any(|c| c.contains("dos")),
        "{:?}",
        info.commits
    );

    let commit =
        launcher_core::updater::apply(&work, &info, Default::default(), &|line| println!("{line}"))
            .expect("apply");
    assert!(!commit.is_empty());
    let text = std::fs::read_to_string(work.join("run.sh")).unwrap();
    assert!(
        text.contains("v2"),
        "el archivo debe estar actualizado: {text}"
    );

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn refuses_when_tree_is_dirty() {
    let base = std::env::temp_dir().join(format!("victory-upd-dirty-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    git(&base, &["init", "-q"]);
    std::fs::write(base.join("setup.sh"), "#!/bin/sh\n").unwrap();
    std::fs::write(base.join("run.sh"), "#!/bin/sh\n").unwrap();
    git(&base, &["add", "."]);
    git(&base, &["commit", "-qm", "uno"]);
    // sin remoto pero con cambios: el error debe nombrar el archivo
    std::fs::write(base.join("run.sh"), "#!/bin/sh\n# tocado\n").unwrap();
    let err = launcher_core::updater::check(&base).unwrap_err();
    assert!(err.contains("run.sh"), "{err}");
    let _ = std::fs::remove_dir_all(&base);
}
