# v0.7.2

Captura de tecla también para el menú de Z-ROX.

## Menú Z-ROX

- El campo de tecla de Z-ROX tiene ahora el mismo botón **Grabar** que el menú
  del juego.
- Al pulsarlo, la siguiente tecla o combinación queda capturada:
  - letras y números: `K`, `7`
  - funciones: `F1`–`F12`
  - `Espacio`, `Tab`, `Retroceso`, `Enter`, `Esc`, `Inicio`, `Fin`, `RePág`,
    `AvPág`, `Insert`, `Supr`, flechas
  - `,`, `-`, `.`
  - combinaciones con `Ctrl`, `Shift` o `Alt`: `Ctrl+K`, `Shift+F5`…
- `Esc` cancela la captura; el botón `F4` vuelve al valor por defecto.
- Se mantiene el aviso si eliges una tecla que ya usa el trainer (`F5`–`F12`).

La captura también funciona escribiendo el nombre a mano en el campo, como
antes.

## Menú del juego

Sin cambios respecto a v0.7.1: cualquier tecla soportada, guardado al cerrar y
`VICTORY_MENU_KEY`.

## Verificación

- `cargo test` del launcher, con pruebas de captura y combinaciones.
- UI revisada en Ajustes.

```sh
sha256sum -c SHA256SUMS
```
