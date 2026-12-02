# Victory-xmem-tux

Launcher gráfico para Linux de los ports oficiales de VIctory-xmem.

Este repositorio **no contiene el port**. Solo contiene:

- `launcher/` — interfaz, detección de GPU, instalación y actualización.
- `launcher/patches/` — parches propios que se aplican encima del oficial.
- `build-appimage.sh` — empaquetado del AppImage.

## Ports oficiales

- AMD RDNA2+: [lobomfz/VIctory-xmem](https://github.com/lobomfz/VIctory-xmem)
- NVIDIA RTX: [CrumbleCode/VIctory-xmem-Nvidia](https://github.com/CrumbleCode/VIctory-xmem-Nvidia)

El launcher detecta la GPU y elige el backend. Las carpetas son independientes:

```
~/VIctory-xmem          # AMD
~/VIctory-xmem-nvidia   # NVIDIA
```

Las actualizaciones vienen del `origin/main` del repo oficial correspondiente.
El launcher descarga, reaplica sus parches y decide si basta con los scripts,
si conviene rehacer la caché de pipelines o si hay que recompilar.

## Parches

Solo se mantienen mejoras que todavía no estén upstream:

- fix del perfil Series S (AMD y NVIDIA);
- permiso de ejecución de `tools/doctor.sh` en la línea NVIDIA.

Si un parche deja de aplicar porque el oficial cambió, la actualización se
revierte al commit anterior y se avisa. La idea es enviar estos cambios como
PR y quitarlos del launcher cuando estén aceptados.

## Uso

El AppImage se publica en **Releases**.

```sh
chmod +x Victory-Launcher-x86_64.AppImage
./Victory-Launcher-x86_64.AppImage
```

En Ajustes se elige el backend (`Automático`, `AMD` o `NVIDIA`) y si se
actualiza el port automáticamente.

## Compilar

```sh
cargo build --release --manifest-path launcher/Cargo.toml
./build-appimage.sh
```

## Créditos

Basado en [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) y en la línea
NVIDIA [VIctory-xmem-Nvidia](https://github.com/CrumbleCode/VIctory-xmem-Nvidia).

GPL-3.0. Consulta [LICENSE](LICENSE).
