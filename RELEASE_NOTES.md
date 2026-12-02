# v0.2.2

Correcciones de instalación sobre v0.2.1.

## Launcher

- Pasa `ACCEPT_MS_LICENSE=1` al `setup.sh` del port combinado, que es el que
  usa la línea NVIDIA. Antes solo pasaba `XWIN_ACCEPT_LICENSE` y la instalación
  se detenía pidiendo aceptar la licencia del SDK.
- Comprueba el locale ejecutándolo en un bash hijo, no solo mirando
  `locale -a`; si `es_ES`/`en_US` no carga, `run.conf` usa `C.UTF-8`.
- Mantiene la detección de port antiguo y la reinstalación desde cero.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
