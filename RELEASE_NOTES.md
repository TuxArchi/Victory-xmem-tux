# v0.8.1

Revisión de la interfaz de v0.8.0: los registros llegan hasta el final, los
botones de la cabecera no se pisan y cada columna de Mantenimiento se desplaza
por su cuenta.

## Arreglos

- **Botones que se pisaban.** En la cabecera del registro de Mantenimiento,
  «Cancelar» y «Copiar» tapaban la etiqueta «en curso» cuando el panel era
  estrecho. La nueva barra `widgets::toolbar` mide el contenido y, si las
  acciones no caben en una fila, las baja a una segunda fila. La cabecera de
  Registro usa el mismo componente.
- **Hueco debajo del registro.** Las líneas se medían con un espaciado y se
  pintaban con otro, así que el desplazamiento creía que había más contenido
  del que se dibujaba y quedaba un espacio vacío al final. `widgets::mono_log`
  mide y pinta con el mismo espaciado. Afecta a Registro, Mantenimiento y
  «Detalles técnicos» de Inicio.
- **Columnas independientes en Mantenimiento.** Las dos columnas compartían la
  posición de desplazamiento: al bajar solo el registro de la derecha, también
  se movía la lista de acciones. Cada una tiene ahora su propio `id_salt`.
- **Documentación de diseño.** `DESIGN.md` queda con las secciones estándar y
  los valores de `theme.rs`; `design.json` pasa a la paleta coral y atardecer
  del código.

## Qué no cambia

- La instalación, las dependencias, la compilación, la preparación de caché,
  las actualizaciones y los parches del port siguen usando el mismo código.
- No hay dependencias nuevas. Se mantienen los backends AMD/NVIDIA, Z-ROX y la
  ventana de progreso de pipelines.

## Verificación

- `cargo test`: 56 pruebas correctas (42 de `launcher-core`, 4 de parches, 1 de
  actualizador y 9 del lanzador).
- `cargo build --release` sin avisos nuevos; AppImage generado y abierto con
  `--version`.
- Capturas a 1060×720 y al tamaño mínimo de 900×560: las líneas llegan hasta
  abajo del panel, los botones bajan a una segunda fila cuando hace falta y la
  columna izquierda de Mantenimiento se queda arriba mientras el registro baja.

```sh
sha256sum -c SHA256SUMS
```
