# v0.7.4

Botón **Inyectar ahora** para Z-ROX, sin reiniciar la partida.

## Por qué hacía falta

La inyección de Z-ROX es solo en memoria. Si el juego se reinicia (F10 para
aplicar ajustes, un cierre, un benchmark…), el trainer desaparece y hay que
volver a inyectarlo. El lanzador solo lo hacía al pulsar **Jugar**, así que un
reinicio del juego dejaba las teclas sin efecto: parecía que la tecla no
funcionaba.

## Cambio

En **Ajustes → Menú Z-ROX** hay un botón **Inyectar ahora**:

- Se activa cuando hay un `victory.exe run` en marcha y Z-ROX.exe está
  importado.
- Escribe la tecla actual en `zrox.toml` y lanza el inyector contra el juego
  abierto.
- Sirve también para cambiar de tecla sin reiniciar el juego: cambia la tecla,
  pulsa **Inyectar ahora** y prueba.

El mensaje del inyector sigue diciendo “F4” porque es genérico; manda la tecla
de `zrox.toml`.

## Recordatorio

- La tecla del menú del juego y la de Z-ROX deben ser distintas.
- Si el juego se reinicia, vuelve a pulsar **Inyectar ahora**.
- El arreglo de la colisión `K`/`Ctrl+K` de v0.7.3 sigue en el parche del port.

## Verificación

- `cargo test` del launcher.
- Botón visible solo con juego en marcha y Z-ROX importado.

```sh
sha256sum -c SHA256SUMS
```
