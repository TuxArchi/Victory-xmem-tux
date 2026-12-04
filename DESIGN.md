# DESIGN — VIctory Launcher

Mismo lenguaje que el instalador del recompilador (amigable, vidrio, píldoras),
con los colores propios de VIctory. Sin mascota: una insignia redonda con el
icono del estado ocupa su lugar.

## Mundo
- Fondo negro `#0a0610` con la paleta atardecer: océano `#4C5FCA` y violeta
  `#813DBB` arriba a la izquierda, naranja atardecer `#FF885F` abajo a la
  derecha. Su intensidad sigue `App::mood()`: tenue sin juego, más vivo listo
  para jugar, un brillo magenta `#CC46A0` recorre la parte superior mientras
  hay trabajo, ámbar `#FFA948` si falló.
- Paneles de vidrio: blanco 8 %, borde blanco 15 %, borde superior 18 %,
  radio 22, relleno 24 (32 en la tarjeta principal de Inicio).
- Navegación: cabecera con la marca a la izquierda y las cinco pantallas como
  pestañas píldora a la derecha (solo iconos por debajo de 860 px).
- Contenido en una columna centrada de 760 px (1000 px en Mantenimiento y
  Registro, que llenan el alto).

## Color
| token | valor | uso |
|---|---|---|
| ACCENT | `#F76685` (rosa coral) | la única píldora principal por pantalla, interruptores, barra |
| ON_ACCENT | `#2a0812` | texto sobre la píldora |
| TEXT / DIM / FAINT | `#f7f0f4` / `#ccbfcc` / `#ab9fb0` | texto |
| OK / WARN / FAIL | `#7fe3c4` / `#FFA948` / `#ff5a4e` | significados fijos |

## Tipografía
Geist (OFL) en lugar de Söhne. Títulos SemiBold 26–28, cuerpo 15, notas 13,
Geist Mono 12.5 para registros y rutas. Porcentaje grande en SemiBold 34–40.

## Componentes
- Píldoras: principal (coral, 40 px; 54 px «grande» para Jugar / Instalar /
  Reintentar), discreta (vidrio), peligro (rojo suave). Anillo de foco blanco.
- Enlaces de texto para acciones secundarias («Ajustes de imagen · Partidas»).
- Interruptores en lugar de casillas.
- Pasos de instalación como pastillas: hecho (✓ turquesa), en curso (coral
  tintada), fallido (rojo), pendiente (tenue).
- Barra de progreso de 10 px, radio 5.
- «Detalles técnicos» plegado con el registro y «Copiar registro».
- Fallo: vidrio tintado de rojo, causa en palabras simples, «Reintentar».
