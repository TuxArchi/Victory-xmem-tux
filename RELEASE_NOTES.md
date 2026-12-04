# v0.8.0

Nueva interfaz del lanzador, pensada para jugadores que no quieren tocar una
terminal: un solo botón por pantalla, el estado del port siempre visible y los
detalles técnicos escondidos pero a un clic.

## Lo nuevo

- **Fondo Aurora**: negro con brillos que reflejan el estado del port. Tenue
  sin juego, más vivo cuando está listo, magenta mientras instala o prepara la
  caché y ámbar si algo falla.
- **Navegación por pestañas píldora** en la cabecera, en lugar de la barra
  lateral. El contenido va en una columna centrada de paneles de vidrio.
- **Inicio**: insignia de estado, frase en lenguaje llano y un botón grande
  «Jugar» o «Instalar».
  - Mientras instala: porcentaje, «Paso N de M», tiempo transcurrido y los
    pasos como pastillas.
  - Si falla: panel rojo con la causa y «Reintentar».
  - «Detalles técnicos» plegado con el registro y «Copiar registro».
- **Controles**: interruptores en lugar de casillas y una sola acción principal
  (coral) por pantalla.
- **Registro**: búsqueda, filtro de errores, copia y pintado virtualizado; ya
  no muestra códigos de color ANSI.
- **Tipografía e iconos**: Geist (OFL, incluida con su licencia) y Remix Icon.
- **Inglés**: se completan las cadenas de la interfaz nueva.

## Arreglos

- Los ajustes se guardan con un retardo de 450 ms en vez de reescribir
  `run.conf` en cada cuadro. Si cierras la ventana antes de que venza el
  retardo, se guardan al salir.
- El registro se pinta solo con las filas visibles, así que un `last.log`
  grande ya no bloquea la interfaz.
- «Restaurar valores» pide una segunda pulsación para confirmar.
- El nombre de la GPU ya no sale cortado (por ejemplo, «RX 9070»).

## Qué no cambia

- La instalación, las dependencias, la compilación, la preparación de caché,
  las actualizaciones y los parches del port siguen usando el mismo código.
- `launcher-core` solo añade cadenas de traducción; no cambia la lógica.
- No hay dependencias nuevas. Se mantienen los backends AMD/NVIDIA, Z-ROX y la
  ventana de progreso de pipelines.

## Verificación

- `cargo test`: 56 pruebas correctas (42 de `launcher-core`, 4 de parches, 1 de
  actualizador y 9 del lanzador).
- `cargo build --release` y AppImage generado y abierto con `--version`.
- Capturas de las cinco pantallas (Inicio, Partidas, Mantenimiento, Registro y
  Ajustes) en español e inglés, abriendo y cerrando la ventana real.
- Las tarjetas de «instalando» y «falló» se revisaron en el entorno simulado
  del PR; falta verlas con una instalación real.

```sh
sha256sum -c SHA256SUMS
```
