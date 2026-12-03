# v0.4.0

La instalación deja de bloquearse por la GPU. Se puede intentar con cualquier
AMD o NVIDIA, con avisos y un perfil de bajo consumo.

## GPU

- Ya no se exige una NVIDIA RTX de 12 GB con módulos open y ReBAR para instalar
  o jugar: la tarjeta se acepta y el lanzador explica qué queda fuera de lo
  probado.
- Tampoco se bloquea una AMD anterior a RDNA2.
- Avisos visibles en Inicio, Ajustes y el diagnóstico (`--check`).
- Sigue sin haber backend para GPU Intel.

## Perfil de bajo consumo

Se elige solo y se escribe en `run.conf`:

- NVIDIA de menos de 6 GB: Series S, 1280×720, sin ray tracing,
  `VICTORY_TEXTURE_POOL_MB=512` y presupuesto de VRAM con holgura.
- NVIDIA de 6 a 11 GB: Series X, 1920×1080, sin ray tracing y pool reducido.
- AMD de menos de 8 GB: Series X, 1280×720, sin ray tracing y pool reducido.
- En tarjetas dentro de lo probado no se toca nada y se usan los valores del
  port.

Las claves del perfil se actualizan al cambiar de GPU y se borran al volver a
una tarjeta compatible.

## Realidad

El port oficial pide 12 GB en NVIDIA y avisa de que las de 8 GB no llegan al
mundo. El lanzador ya no lo impide, pero no puede garantizar que una GTX 1650
de 4 GB llegue a jugar; el perfil mínimo es el intento más razonable.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
