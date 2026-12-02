# v0.2.1

Correcciones sobre v0.2.0.

## Launcher

- Si el locale `es_ES`/`en_US` no está generado, `run.conf` usa `C.UTF-8` y
  `LANGUAGE` en vez de dejar un locale inválido que hacía avisar a Bash.
- Detecta si el port instalado apunta a otro repositorio (por ejemplo, una
  instalación anterior) y obliga a reinstalar desde cero antes de jugar.
- El instalador borra la carpeta de destino y clona `Victory-xmem-tux`.

## Port

- Sin cambios de comportamiento respecto a v0.2.0: AMD RADV y NVIDIA
  `um-layer`, detección `VICTORY_GPU` y fix de Series S.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
