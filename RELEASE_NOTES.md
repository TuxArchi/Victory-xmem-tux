# v0.7.0

Tecla configurable para el menú de ajustes del juego y guardado automático al
cerrarlo.

## Menú del juego

Nueva opción en **Ajustes → Menú del juego** (solo port AMD):

- **Tecla del menú**: `F1` por defecto; `F2`, `F4`… `F12`. `F3` y `F10` quedan
  reservadas para el panel y para guardar+reiniciar.
- Se escribe `VICTORY_MENU_KEY` en `run.conf` y se aplica al próximo arranque.
- Al cerrar el menú con esa tecla o `Esc`, los cambios se guardan solos. Ya no
  hace falta pulsar `F10` para guardar; `F10` sigue guardando y reiniciando para
  aplicarlos.
- El panel y el pie del menú muestran la tecla configurada.

## Parche del port

El menú del port tenía `F1` fijado en el código. Se añade un parche pequeño a
`crates/victory-gpu/src/host/panel.rs`:

- Lee `VICTORY_MENU_KEY` (`F1`…`F12`, `F1` si falta o no es válida).
- Guarda explícitamente al cerrar el menú.
- Las ayudas del panel y del menú usan la tecla configurada.

El parche se aplica al instalar o actualizar el port y requiere recompilar
`victory.exe`. La opción aparece solo con el backend AMD porque el port NVIDIA
todavía no incluye ese menú.

## Verificación

- `cargo test` del launcher.
- `cargo check` y build del port AMD con el parche.
- Comprobación de que el parche aplica contra el `main` actual de AMD.

```sh
sha256sum -c SHA256SUMS
```
