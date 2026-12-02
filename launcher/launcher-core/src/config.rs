//! `run.conf`: las variables que leen `env.sh` y `run.sh`.
//!
//! Se conserva todo lo que el usuario haya escrito (claves propias y comentarios)
//! y sólo se reemplazan las claves que gestiona el lanzador.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct RunConf {
    lines: Vec<String>,
}

/// Claves que escribe el lanzador, en el orden en que aparecen.
pub const MANAGED: &[&str] = &[
    "GAME",
    "CONSOLE",
    "VICTORY_OUTPUT",
    "VICTORY_BVH_BUILDER",
    "VICTORY_GPU",
];

impl RunConf {
    /// Lee `run.conf`; si no existe, arranca vacío.
    pub fn load(path: &Path) -> Self {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Self {
            lines: text.lines().map(|l| l.to_string()).collect(),
        }
    }

    /// Valor actual de una clave (admite comillas simples o dobles).
    pub fn get(&self, key: &str) -> Option<String> {
        for line in &self.lines {
            if let Some((k, v)) = split(line) {
                if k == key {
                    return Some(unquote(v));
                }
            }
        }
        None
    }

    /// Fija una clave: reemplaza la línea existente o la añade al final.
    pub fn set(&mut self, key: &str, value: &str) {
        let rendered = render(key, value);
        for line in &mut self.lines {
            if let Some((k, _)) = split(line) {
                if k == key {
                    *line = rendered;
                    return;
                }
            }
        }
        self.lines.push(rendered);
    }

    pub fn remove(&mut self, key: &str) {
        self.lines.retain(|line| match split(line) {
            Some((k, _)) => k != key,
            None => true,
        });
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.render())
    }
}

/// Configuración recomendada según la GPU detectada.
///
/// En RDNA2 el perfil `series-s` aborta en `System Init` (issue #66 del repo),
/// así que la elección automática es `series-x`.
pub fn defaults_for(rdna: Option<u8>) -> (&'static str, &'static str, bool) {
    match rdna {
        Some(1) | Some(2) => ("series-x", "1920x1080", false),
        Some(3) | Some(4) => ("series-x", "2560x1440", true),
        _ => ("series-x", "1920x1080", false),
    }
}

/// Igual que [`defaults_for`], teniendo en cuenta el backend.
///
/// El port NVIDIA está probado a 2560x1440 con ray tracing; si no hay backend
/// claro se mantienen los valores por RDNA.
pub fn defaults_for_gpu(
    backend: Option<crate::detect::Backend>,
    rdna: Option<u8>,
) -> (&'static str, &'static str, bool) {
    match backend {
        Some(crate::detect::Backend::Nvidia) => ("series-x", "2560x1440", true),
        _ => defaults_for(rdna),
    }
}

/// Fija `VICTORY_GPU` en `run.conf` (`amd` o `nvidia`).
pub fn set_backend(port_dir: &Path, backend: &str) -> std::io::Result<()> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    conf.set("VICTORY_GPU", backend);
    conf.save(&path)
}

/// Escribe `run.conf` dentro del directorio del port.
pub fn write(
    port_dir: &Path,
    game: &Path,
    console: &str,
    output: &str,
    bvh: bool,
) -> std::io::Result<PathBuf> {
    write_with(port_dir, game, console, output, bvh, None)
}

/// Igual que [`write`], fijando también el idioma del juego.
///
/// `run.sh` vuelca `run.conf` después de sus propias variables, así que estas
/// claves (LANG/LC_ALL/LANGUAGE) llegan al proceso del juego y cambian su
/// idioma. Los locales `es_ES`/`en_US` pueden no estar generados en el sistema;
/// el juego usa la cadena igualmente.
pub fn write_with(
    port_dir: &Path,
    game: &Path,
    console: &str,
    output: &str,
    bvh: bool,
    lang: Option<&str>,
) -> std::io::Result<PathBuf> {
    let path = port_dir.join("run.conf");
    let mut conf = RunConf::load(&path);
    conf.set("GAME", &game.to_string_lossy());
    conf.set("CONSOLE", console);
    conf.set("VICTORY_OUTPUT", output);
    conf.set("VICTORY_BVH_BUILDER", if bvh { "1" } else { "0" });
    if let Some(lang) = lang {
        let (locale, language) = if lang.to_ascii_lowercase().starts_with("en") {
            ("en_US.UTF-8", "en")
        } else {
            ("es_ES.UTF-8", "es")
        };
        // Si el locale no está generado, Bash avisa al leer run.conf y el
        // juego no lo puede usar. Se cae a C.UTF-8, que siempre existe.
        let locale = if locale_available(locale) {
            locale
        } else {
            "C.UTF-8"
        };
        conf.set("LANG", locale);
        conf.set("LC_ALL", locale);
        conf.set("LANGUAGE", language);
    }
    conf.save(&path)?;
    Ok(path)
}

fn locale_available(locale: &str) -> bool {
    let Ok(out) = Command::new("locale").arg("-a").output() else {
        return false;
    };
    let want = normalize_locale(locale);
    let listed = String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|line| normalize_locale(line) == want);
    listed && locale_works(locale)
}

/// `locale -a` puede listar un locale que setlocale no puede cargar. Se
/// comprueba en un bash hijo, que es quien imprime el aviso.
fn locale_works(locale: &str) -> bool {
    let Ok(out) = Command::new("bash")
        .args(["-c", ":"])
        .env("LC_ALL", locale)
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let err = String::from_utf8_lossy(&out.stderr);
    !err.contains("setlocale") && !err.contains("LC_ALL")
}

fn normalize_locale(locale: &str) -> String {
    locale
        .trim()
        .to_ascii_lowercase()
        .replace('-', "")
        .replace('_', "")
}

fn split(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    if trimmed.starts_with('#') || trimmed.is_empty() {
        return None;
    }
    let (k, v) = trimmed.split_once('=')?;
    let key = k.trim();
    if key.is_empty() || key.contains(char::is_whitespace) {
        return None;
    }
    Some((key, v.trim()))
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        let (a, _b) = (bytes[0], bytes[v.len() - 1]);
        if a == b'"' || a == b'\'' {
            return v[1..v.len() - 1].to_string();
        }
    }
    v.to_string()
}

/// `GAME` va entre comillas porque las rutas suelen tener espacios; el resto no.
fn render(key: &str, value: &str) -> String {
    if key == "GAME" || value.contains(char::is_whitespace) {
        format!("{key}=\"{value}\"")
    } else {
        format!("{key}={value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_unknown_keys_and_comments() {
        let mut c = RunConf::default();
        c.lines = vec!["# mío".into(), "MUTE=1".into(), "GAME=\"/viejo\"".into()];
        c.set("GAME", "/nuevo disco/GTA VI XBOX");
        c.set("CONSOLE", "series-x");
        let text = c.render();
        assert!(text.contains("# mío"));
        assert!(text.contains("MUTE=1"));
        assert!(text.contains("GAME=\"/nuevo disco/GTA VI XBOX\""));
        assert!(text.contains("CONSOLE=series-x"));
        assert_eq!(c.get("GAME").as_deref(), Some("/nuevo disco/GTA VI XBOX"));
    }

    #[test]
    fn replaces_instead_of_duplicating() {
        let mut c = RunConf::default();
        c.set("GAME", "/a");
        c.set("GAME", "/b");
        assert_eq!(c.render().lines().count(), 1);
    }

    #[test]
    fn ignores_comments_and_blank_lines() {
        let mut c = RunConf::default();
        c.lines = vec![" ".into(), "# GAME=/x".into()];
        assert_eq!(c.get("GAME"), None);
    }

    #[test]
    fn language_locale_is_available() {
        let dir = std::env::temp_dir().join(format!("victory-locale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = write_with(
            &dir,
            Path::new("/tmp/juego"),
            "series-x",
            "1920x1080",
            false,
            Some("es"),
        )
        .unwrap();
        let conf = RunConf::load(&path);
        let locale = conf.get("LC_ALL").unwrap();
        assert!(locale_available(&locale), "{locale}");
        assert_eq!(conf.get("LANGUAGE").as_deref(), Some("es"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
