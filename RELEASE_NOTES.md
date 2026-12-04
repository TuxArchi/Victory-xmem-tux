# v0.7.3

Corrige la colisión entre la tecla del menú del juego y los atajos de Z-ROX.

## Qué pasaba

El menú del port usaba `K` y se abría también con `Ctrl+K`, porque consultaba la
tecla sin mirar los modificadores. Así `Ctrl+K` abría los ajustes gráficos en
vez de (o encima de) el menú de Z-ROX.

## Corrección

El parche del port añade `menu-key-modifiers.patch`:

- Una tecla simple del menú del juego ya no se dispara si `Ctrl`, `Shift` o
  `Alt` están pulsados.
- `K` sigue abriendo los ajustes gráficos.
- `Ctrl+K` queda libre para Z-ROX.

Con eso la configuración actual (`VICTORY_MENU_KEY=K`, Z-ROX `Ctrl+K`) funciona:
`K` abre gráficos y `Ctrl+K` abre Z-ROX.

## Actualizar

El código del port ya está parcheado en esta instalación, pero el
`victory.exe` que está corriendo es el anterior. Hay que salir del juego y
ejecutar **Instalar / reparar** (o **Actualizar**) para recompilarlo.

Si después de eso `Ctrl+K` siguiera sin abrir Z-ROX, cambia la tecla de Z-ROX a
`F4`; es la tecla por defecto del mod y no colisiona con `K`.

## Parches

La línea AMD aplica ahora dos parches en orden:

1. `menu-key-and-save.patch`: tecla configurable, guardado al cerrar.
2. `menu-key-modifiers.patch`: una tecla simple ignora `Ctrl/Shift/Alt`.

La CI aplica los parches de forma acumulativa contra el `main` oficial.

PR upstream actualizado: <https://github.com/lobomfz/VIctory-xmem/pull/389>

## Verificación

- `cargo test` del launcher.
- `cargo check` del port con los dos parches.
- La CI comprueba los dos parches en orden.

```sh
sha256sum -c SHA256SUMS
```
