# v0.5.0

Ventana con barra de progreso mientras el port prepara los pipelines después de
la primera partida.

## Qué hace

- Cuando el juego cierra para preparar pipelines (PR #333 del port), se abre una
  ventana aparte con:
  - barra de progreso y porcentaje;
  - pipelines hechos / totales;
  - ritmo actual (pipelines/s);
  - tiempo transcurrido y tiempo restante estimado.
- La ventana la abre un vigilante en segundo plano, no el lanzador principal.
  Por eso funciona aunque **Cerrar al jugar** esté activado y el lanzador ya se
  haya cerrado.
- Si la preparación termina (`85505 made in 372 s`), muestra **Listo. Abriendo
  el juego…** y se cierra a los 6 s.
- Si el juego se cierra a mitad, avisa de que se reanudará en el próximo
  arranque.
- No hay botón de cancelar: cerrar la ventana no detiene la preparación.

## Ajustes

Nueva opción **Progreso de pipelines** en Ajustes → Comportamiento, activada por
defecto. Si se desactiva, el lanzador se comporta como antes.

Solo aparece cuando hay una primera preparación pendiente (menos de 20.000
pipelines conocidos). En partidas normales no se lanza ningún proceso extra.

## Detalles técnicos

- El progreso se lee de `local/run/last.log` de forma incremental, siguiendo el
  symlink cuando `run.sh` reinicia el juego.
- Se contemplan tanto el avance `N of M, S s` como la línea final
  `N made in S s`, porque el `warm` puede terminar con menos pipelines de los
  previstos.
- El vigilante y la ventana van en su propia sesión (`setsid`), así que
  sobreviven al cierre del lanzador y no heredan el montaje del AppImage.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
