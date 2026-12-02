# Victory-xmem-tux

Port combinado de [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) para
Linux, con dos rutas de memoria:

- **AMD RDNA2+**: RADV parcheada (Mesa).
- **NVIDIA RTX**: capa `nvidia/um-layer` con los módulos open de NVIDIA.

Incluye el launcher con la interfaz nueva en `launcher/`, selección automática
o manual del backend y el fix del perfil Series S.

## Requisitos

- AMD RDNA2 o superior, o NVIDIA RTX con al menos 12 GB de VRAM.
- NVIDIA: módulos open (`nvidia-open`), driver 615 (evitar 620.70) y
  Resizable BAR activado.
- Linux, Proton/GE-Proton y Vulkan.
- Para compilar: LLVM 19 o superior, MinGW con `widl`, Rust, glslang, meson y
  ninja. `setup.sh` indica lo que falte y cómo instalarlo.

## Uso

```sh
./setup.sh
./run.sh doctor
./run.sh play
```

El port detecta la GPU y elige `VICTORY_GPU=amd|nvidia`. El launcher también
permite fijar el backend en **Automático / AMD / NVIDIA**.

Configura `GAME` en `run.conf` (o deja que el launcher lo escriba).

## Lanzador

El AppImage para Linux x86_64 se publica en **Releases**.

Código fuente y compilación:

```sh
cargo build --release --manifest-path launcher/Cargo.toml
./build-appimage.sh
```

El launcher detecta AMD/NVIDIA, valida driver, módulos open, ReBAR y VRAM, y
bloquea la instalación si no hay una GPU compatible.

## Créditos

Basado en [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) y en la línea
NVIDIA [VIctory-xmem-Nvidia](https://github.com/CrumbleCode/VIctory-xmem-Nvidia).

GPL-3.0. Consulta [LICENSE](LICENSE).
