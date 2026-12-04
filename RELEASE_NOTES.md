# v0.7.6

Revisión final del launcher para el menú mod, con el aviso de incompatibilidad
en AMD.

## Lo que ya estaba corregido

- **v0.7.5**: `zrox.toml` se escribe en la carpeta del juego, no junto a
  `victory.exe`.
- **v0.7.4**: botón **Inyectar ahora** para reinyectar sin reiniciar.
- **v0.7.3**: el menú del juego con una tecla simple ya no se abre con
  `Ctrl/Shift/Alt`; `K` y `Ctrl+K` dejan de chocar.
- **v0.7.2**: captura de tecla/combinación para Z-ROX.
- **v0.7.1**: cualquier tecla para el menú del juego y guardado al cerrarlo.

## Lo nuevo en v0.7.6

- Aviso visible en **Ajustes → Menú Z-ROX** cuando el backend es AMD:
  Z-ROX puede cerrar el juego al abrir el menú con el fallo de GPU
  `0x887A0005`.
- **Z-ROX sigue desactivado por defecto**. El aviso no impide activarlo, pero
  deja claro que es un problema del mod en este port, no de la tecla ni del
  lanzador.

## Qué no puede arreglar el launcher

`zrox.log` confirma que el menú **sí abrió**:

```
config: embedded 307 bytes, zrox.toml read
action `menu` on L
menu: on screen
menu: shown
```

Y justo después el juego terminó con el fallo de GPU del crash log
(`0x887A0005`). Eso ocurre dentro del mod/capa gráfica; el lanzador no puede
cambiarlo. Hasta que Z-ROX se actualice para el port AMD, activarlo vuelve a
tumbar la partida.

## Estado dejado

- Juego abierto y estable sin Z-ROX.
- Para el próximo arranque: **Series X**, **FSR 4 off**, **Z-ROX off**, perfil
  bajo y 30 fps.
- El launcher no inyecta Z-ROX con esa configuración.

## Verificación

- `cargo test` del launcher.
- `zrox.log` con la lectura del archivo y la tecla L.
- Crash log `0x887A0005` documentado.

```sh
sha256sum -c SHA256SUMS
```
