# v0.7.1

La tecla del menú del juego puede ser cualquier tecla, no solo F1–F12.

## Menú del juego

En **Ajustes → Menú del juego** (port AMD):

- Campo de texto para escribir la tecla y botón **Grabar**: pulsa la tecla que
  quieras y queda capturada.
- Acepta letras (`A`–`Z`), números (`0`–`9`), `F1`–`F24`, `Espacio`, `Tab`,
  `Retroceso`, `Inicio`, `Fin`, `RePág`, `AvPág` y signos como `-`, `=`, `,`,
  `.`, `/`, `;`, `'`, `[`, `]`, `\` o `` ` ``.
- Las teclas que usa el propio menú siguen reservadas: flechas, `Enter`, `Esc`,
  `Supr`, `F3` (panel) y `F10` (guardar y reiniciar).
- Se guarda en `VICTORY_MENU_KEY` y se aplica al próximo arranque.
- Al cerrar el menú con esa tecla o `Esc`, los cambios se guardan solos. `F10`
  sigue guardando y reiniciando para aplicarlos.

## Parche del port

Se amplía `menu-key-and-save.patch`:

- Parser de cualquier tecla soportada, no solo `F1`–`F12`.
- `F1` si el valor falta, no es válido o pisa una tecla del menú.
- Guardado explícito al cerrar.
- El panel y el pie del menú muestran la tecla configurada.

El parche se aplica al instalar o actualizar el port y requiere recompilar
`victory.exe`. En esta instalación ya se aplicó y se reconstruyó.

## Verificación

- `cargo test` del launcher (incluye captura y validación de teclas).
- `cargo check` y build del port AMD con el parche.
- PR upstream actualizado: <https://github.com/lobomfz/VIctory-xmem/pull/389>

```sh
sha256sum -c SHA256SUMS
```
