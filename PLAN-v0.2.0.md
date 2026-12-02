# Plan v0.2.0 — Victory-xmem-tux

Objetivo: un solo port combinado con las dos rutas de memoria (AMD RADV y
NVIDIA `um-layer`), un launcher con la interfaz nueva, selección de backend
según la GPU detectada y un AppImage publicado como `v0.2.0`.

Repo: `TuxArchi/Victory-xmem-tux` (privado hasta la publicación).

## Fase 0 — Repositorio y port combinado

- [x] Crear el árbol de trabajo `~/Victory-xmem-tux` desde
      `CrumbleCode/VIctory-xmem-Nvidia`.
- [x] Conservar el soporte AMD y NVIDIA que ya trae ese port.
- [x] Añadir el fix de Series S (`run.sh` y `apps/victory/src/run.rs`).
- [x] Revisar `env.sh`: `VICTORY_GPU=amd|nvidia`, ICD de NVIDIA, capa
      `um-layer` y selección automática.
- [ ] Verificar el arranque del port en AMD (fase 4).
- [x] Crear el repo `TuxArchi/Victory-xmem-tux` y dejarlo como origen.

## Fase 1 — Importar la interfaz nueva

- [x] Extraer `source-darkui` (ZIP de Descargas) en `launcher/`.
- [x] Verificar que compila y reproduce la interfaz nueva.
- [x] Reaplicar los arreglos ya hechos:
      - [x] VRAM redondeada en el tile de Inicio.
      - [x] Tamaño recursivo del conjunto de datos.
      - [x] Instalación desde cero (`port::wipe`).
      - [x] `REPO_URL` al port combinado.
- [x] Eliminar la shim de tamaño y el wrapper `usr/bin/git`: ya no son
      necesarios al compilar desde fuente.

## Fase 2 — Detección de GPU y backend

- [x] Ampliar `detect::Gpu` con AMD/NVIDIA, VRAM y datos de driver.
- [x] NVIDIA: leer `nvidia-smi` y `/proc/driver/nvidia/version`.
- [x] Ajuste `backend = auto|amd|nvidia` en `config.toml`.
- [x] Reglas:
      - AMD RDNA2+ → backend AMD.
      - NVIDIA RTX ≥ 12 GB, módulos open, ReBAR → backend NVIDIA.
      - iGPU + dGPU → preferir la dGPU.
      - Nada compatible → bloquear Instalar/Jugar.
- [x] Fijar `VICTORY_GPU=amd|nvidia` en `run.conf`/entorno.
- [x] Mostrar backend y GPU en Inicio y Ajustes.
- [x] Tests de selección con GPUs sintéticas.

## Fase 3 — Instalación, doctor y cambio de backend

- [x] Pasar `VICTORY_GPU` a `setup.sh`, `run.sh shaders|warm|play`.
- [x] Botón `run.sh doctor` en Mantenimiento (log en la UI).
- [x] Dependencias NVIDIA: la lista existente ya cubre LLVM/clang-cl,
      lld-link, widl, glslang, meson.
- [x] Marcador `.victory-backend` para detectar cambio de backend y pedir
      volver a ejecutar `setup.sh`.
- [x] Mantener la instalación desde cero y el clonado del fork.

## Fase 4 — Build y pruebas en AMD

- [x] Compilar el launcher desde `launcher/`.
- [x] Generar AppImage desde fuente (`build-appimage.sh`).
- [x] Verificar `--check`: AMD, 8 GB, 209 GB, backend AMD.
- [x] Probar la interfaz en escritorio (arranque sin fallos).
- [x] Probar instalación desde el AppImage (borrado, clonado y `VICTORY_GPU`).
- [ ] Probar el port combinado en AMD (`setup.sh`/`run.sh doctor`).

## Fase 5 — Publicación v0.2.0

- [x] README del repo combinado (sin detalles del contenido del juego).
- [x] `RELEASE_NOTES.md` de v0.2.0.
- [x] Push de `TuxArchi/Victory-xmem-tux`.
- [x] Release `v0.2.0` con AppImage y `SHA256SUMS`.
- [x] Verificar descarga y checksum.

## Fase 6 — Validación NVIDIA

- [ ] Documentar requisitos: RTX, 12 GB, módulos open, driver 615, ReBAR.
- [ ] Probar en la RTX 4070 Ti: detección, `run.sh doctor`, instalación y
      arranque.
- [ ] Ajustar mensajes del launcher según el resultado.
