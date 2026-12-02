# v0.2.3

Corrección de seguridad para NVIDIA.

## Launcher

- Bloquea el backend NVIDIA si Resizable BAR está desactivado
  (BAR1 <= 256 MiB), con un mensaje para activar Above 4G Decoding y
  Re-Size BAR en la BIOS.
- Motor de selección y tests actualizados.

## Port

- Sin cambios de comportamiento: AMD RADV / NVIDIA `um-layer`, `VICTORY_GPU`
  y fix de Series S.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
