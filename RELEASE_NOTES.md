# v0.3.0

`Victory-xmem-tux` pasa a ser solo el launcher. El port ya no se distribuye
dentro del repo.

## Launcher

- Backend AMD/NVIDIA con repos oficiales:
  - AMD: `lobomfz/VIctory-xmem`
  - NVIDIA: `CrumbleCode/VIctory-xmem-Nvidia`
- Carpetas independientes por backend.
- Instalación desde cero del port oficial elegido.
- Capa de parches aplicada tras clonar/actualizar.
- Actualización desde `origin/main` del oficial, con rollback si un parche
  deja de aplicar.
- Actualización automática opcional en Ajustes.
- Comprobación de repos oficiales en Mantenimiento.
- Se mantienen: detección de GPU/VRAM/ReBAR, Series S, tamaño recursivo,
  locale y doctor.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
