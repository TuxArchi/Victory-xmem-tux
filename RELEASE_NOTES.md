# v0.2.4

Verificación de repos oficiales.

## Launcher

- Nueva acción **Repos oficiales** en Mantenimiento.
- Ejecuta `tools/check-upstreams.sh` y muestra cuántos commits nuevos hay en:
  - AMD: `lobomfz/VIctory-xmem`
  - NVIDIA: `CrumbleCode/VIctory-xmem-Nvidia`
- No cambia el port: solo informa. Las actualizaciones del launcher siguen
  viniendo de `TuxArchi/Victory-xmem-tux`.

## Port

- Incluye `tools/check-upstreams.sh` y añade los remotos `amd`/`nvidia` si
  faltan.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
