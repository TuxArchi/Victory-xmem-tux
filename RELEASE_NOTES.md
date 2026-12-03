# v0.3.2

Arregla la actualización que fallaba al pasar al `main` nuevo del port AMD.

## Actualización

- El oficial AMD (`842767a`) reescribió `run.sh` y el parche de Series S ya no
  aplicaba en ese archivo. La actualización se revertía al commit anterior.
- El parche AMD ahora solo toca `apps/victory/src/run.rs`; la parte de
  `run.sh` era redundante porque el oficial ya desactiva `VICTORY_FSR_4K` en
  Series S.
- `VICTORY_UPSCALER` vacío cuenta como no definido.
- Si un parche deja de aplicar por un cambio de contexto, se intenta un merge
  a tres bandas antes de rendirse.
- Nuevo botón **Actualizar sin parches** cuando un parche bloquea la
  actualización. Deja el port al día, pero sin el fix de Series S.
- CI diaria que comprueba los parches contra el `main` de AMD y NVIDIA.

## Parches

- AMD: Series S, solo `run.rs`.
- NVIDIA: Series S y permiso de ejecución de `tools/doctor.sh`.
- Verificados contra los `main` actuales de ambos oficiales.

## Verificación

```sh
sha256sum -c SHA256SUMS
```

Actualización probada de `32b136e` a `842767a`: solo `run.rs` queda modificado
y `run.sh` queda limpio.
