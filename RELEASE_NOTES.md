# v0.3.1

Ajuste sobre v0.3.0.

## Launcher

- El botón **Ejecutar doctor** solo aparece si el port oficial trae
  `tools/doctor.sh` (la línea NVIDIA). En AMD no se muestra, porque el oficial
  no lo incluye; el diagnóstico de GPU/VRAM/ReBAR sigue en el launcher.

## Port

- Sin cambios: sigue instalando y actualizando los repos oficiales.
- La capa de parches y el rollback se mantienen.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
