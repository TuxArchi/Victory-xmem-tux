# v0.2.0

Primera versión del port combinado.

## Port

- Ruta AMD: RADV parcheada sobre Mesa.
- Ruta NVIDIA: capa `um-layer` con los módulos open, ICD de NVIDIA y ReBAR.
- Detección automática `VICTORY_GPU=amd|nvidia`.
- Fix del perfil Series S: conserva el upscaler integrado.

## Launcher

- Interfaz nueva compilada desde `launcher/`.
- Backend **Automático / AMD / NVIDIA**.
- Detección de GPU NVIDIA: VRAM, driver, módulos open y ReBAR.
- Bloqueo de instalar/jugar si la GPU no es compatible.
- VRAM mostrada con redondeo correcto.
- Peso del conjunto de datos con subdirectorios incluidos.
- Instalación desde cero: borra la carpeta de destino antes de clonar.
- Botón de diagnóstico (`run.sh doctor`) en Mantenimiento.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
