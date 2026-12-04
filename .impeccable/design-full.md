---
name: VIctory Launcher
description: Instalador y lanzador de VIctory xmem, con el lenguaje amable del instalador del recompilador en los colores de VIctory.
colors:
  ground: "#0a0610"
  glass: "rgba(255,255,255,0.08)"
  glass-stroke: "rgba(255,255,255,0.15)"
  glass-top-edge: "rgba(255,255,255,0.18)"
  hairline: "rgba(255,255,255,0.09)"
  popup: "#1a1222"
  text: "#f7f0f4"
  text-dim: "#ccbfcc"
  text-faint: "#ab9fb0"
  glow-ocean: "#4c5fca"
  glow-violet: "#813dbb"
  glow-magenta: "#cc46a0"
  glow-sunset: "#ff885f"
  accent-coral: "#f76685"
  accent-coral-hover: "#ff86a0"
  accent-coral-down: "#e05270"
  on-accent: "#2a0812"
  ok: "#7fe3c4"
  warn: "#ffa948"
  fail: "#ff5a4e"
typography:
  display:
    fontFamily: "Geist SemiBold"
    fontSize: "28px"
    fontWeight: 600
  headline:
    fontFamily: "Geist SemiBold"
    fontSize: "26px"
    fontWeight: 600
  title:
    fontFamily: "Geist Medium"
    fontSize: "17px"
    fontWeight: 500
  body:
    fontFamily: "Geist"
    fontSize: "15px"
    fontWeight: 400
  label:
    fontFamily: "Geist"
    fontSize: "13px"
    fontWeight: 400
  data:
    fontFamily: "Geist Mono"
    fontSize: "12.5px"
    fontWeight: 400
rounded:
  sm: "12px"
  panel: "22px"
  pill: "9999px"
spacing:
  row-gap: "10px"
  panel: "24px"
  panel-hero: "32px"
components:
  button-primary:
    backgroundColor: "{colors.accent-coral}"
    textColor: "{colors.on-accent}"
    typography: "{typography.body}"
    rounded: "{rounded.pill}"
    padding: "8px 16px"
    height: "40px"
  button-primary-hover:
    backgroundColor: "{colors.accent-coral-hover}"
  button-primary-big:
    backgroundColor: "{colors.accent-coral}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.pill}"
    padding: "8px 30px"
    height: "54px"
  button-quiet:
    backgroundColor: "{colors.glass}"
    textColor: "{colors.text}"
    rounded: "{rounded.pill}"
    padding: "8px 16px"
    height: "40px"
  button-danger:
    textColor: "{colors.fail}"
    rounded: "{rounded.pill}"
    padding: "8px 16px"
    height: "40px"
  chip:
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "4px 11px"
  panel:
    backgroundColor: "{colors.glass}"
    rounded: "{rounded.panel}"
    padding: "24px"
  switch:
    backgroundColor: "{colors.accent-coral}"
    rounded: "{rounded.pill}"
    width: "40px"
    height: "22px"
  progress-bar:
    backgroundColor: "{colors.accent-coral}"
    rounded: "5px"
    height: "10px"
---

# Design System: VIctory Launcher

## Overview

**Creative North Star: "El atardecer que dice el estado"**

Mismo lenguaje que el instalador del recompilador (amigable, vidrio, píldoras),
con los colores propios de VIctory. Sin mascota: una insignia redonda con el
icono del estado ocupa su lugar.

Fondo negro con la paleta atardecer: océano y violeta arriba a la izquierda,
naranja atardecer abajo a la derecha. Su intensidad sigue `App::mood()`: tenue
sin juego, más vivo listo para jugar, un brillo magenta recorre la parte
superior mientras hay trabajo y ámbar si falló. Encima, paneles de vidrio con
el contenido; una sola acción principal por pantalla.

**Key Characteristics:**
- Brillos de fondo que reflejan el estado del port.
- Paneles de vidrio con borde superior más claro.
- Una sola píldora coral principal por pantalla.
- Geist para la interfaz, Geist Mono para registros, rutas y cifras de máquina.
- Interruptores en lugar de casillas; pasos de instalación como pastillas.

## Colors

Negro cálido de fondo, brillos de atardecer que cambian con el estado y un
único coral para actuar.

### Primary
- **Rosa coral** (accent-coral): la única píldora principal por pantalla,
  interruptores encendidos y barra de progreso. Al pasar el puntero se aclara
  (accent-coral-hover) y al pulsar se oscurece (accent-coral-down). El texto
  encima va en on-accent.

### Secondary
- **Brillos de atardecer** (glow-ocean, glow-violet, glow-sunset): solo en el
  fondo, nunca en texto ni controles. Océano y violeta arriba a la izquierda,
  atardecer abajo a la derecha.
- **Magenta de trabajo** (glow-magenta): el brillo que recorre la parte
  superior mientras hay un trabajo en marcha.

### Neutral
- **Fondo** (ground): negro cálido bajo todo.
- **Vidrio** (glass, glass-stroke, glass-top-edge): blanco al 8 % con borde al
  15 % y un brillo del 18 % en el borde superior.
- **Líneas finas** (hairline): separadores dentro de los paneles.
- **Texto** (text, text-dim, text-faint): principal, secundario y notas.
- **Menús** (popup): cuerpo opaco de menús, listas desplegables y avisos.

### Semantic
- **OK / WARN / FAIL** (ok, warn, fail): significados fijos; nunca decorativos.

### Named Rules
**The Live Glow Rule.** Los brillos siempre reflejan `App::mood()`; nunca son
decoración fija.

**The One Coral Rule.** Una sola píldora coral por pantalla. Todo lo demás es
vidrio discreto.

## Typography

**Display Font:** Geist SemiBold
**Body Font:** Geist (Regular y Medium)
**Label/Mono Font:** Geist Mono

**Character:** Geist (OFL) en lugar de Söhne, que no se puede redistribuir.
Neutra y precisa; la jerarquía sale del tamaño y el peso, no del color.

### Hierarchy
- **Display** (SemiBold, 28 px): el título del estado en Inicio.
- **Headline** (SemiBold, 26 px): el título de cada pantalla.
- **Title** (Medium, 17 px): títulos de sección dentro de un panel.
- **Body** (Regular, 15 px; Medium en botones y pestañas): texto y controles.
- **Label** (Regular, 13 px): notas y ayudas bajo los títulos.
- **Data** (Geist Mono, 12,5 px): registros, rutas, commits y tamaños.
- El porcentaje grande del progreso va en SemiBold 34–40 px.

### Named Rules
**The No-Kicker Rule.** Nada de etiquetas pequeñas encima de un título.

**The Mono Means Machine Rule.** Geist Mono solo para lo que escribió una
máquina (registros, rutas, commits, tamaños), nunca como adorno.

## Layout

Cabecera con la marca a la izquierda y las cinco pantallas como pestañas
píldora a la derecha; por debajo de 860 px de ancho, las pestañas muestran
solo el icono. El contenido va en una columna centrada de 760 px que se
desplaza entera (Inicio, Partidas, Ajustes). Mantenimiento y Registro usan
1000 px, llenan el alto y desplazan por dentro: Mantenimiento en dos columnas
(acciones a la izquierda, registro del trabajo a la derecha), cada una con su
propio desplazamiento.

Ventana mínima de 900 × 560 px. Separación de 10 px entre elementos.

### Named Rules
**The Own Scroll Rule.** Cada zona desplazable tiene su propio identificador:
dos columnas nunca comparten posición.

**The Wrap, Don't Overlap Rule.** Una cabecera con acciones a la derecha pasa
las acciones a una segunda fila cuando no caben (`widgets::toolbar`); nunca se
pisan con el título.

## Elevation & Depth

Profundidad por capas de vidrio sobre el fondo, no por sombras. Los paneles
son planos. Solo los avisos flotantes llevan sombra.

### Shadow Vocabulary
- **Aviso** (desplazamiento 8 px, desenfoque 22 px, negro al 63 %): avisos
  flotantes sobre el contenido.

### Named Rules
**The No Nested Glass Rule.** Nunca un panel de vidrio dentro de otro.

## Shapes

Formas redondeadas y amables. Paneles con radio 22 px; controles y etiquetas
completamente redondeados (píldoras); campos de texto con radio 12 px; la
barra de progreso con radio 5 px. Bordes de 1 px; nunca una franja de color en
un solo lado.

## Components

### Buttons
- **Shape:** píldora (completamente redondeada), 40 px de alto.
- **Primary:** coral con texto oscuro, SemiBold. La variante grande (54 px,
  17 px de texto, 30 px de relleno lateral) es para Jugar, Instalar y
  Reintentar.
- **Quiet:** vidrio con borde fino y texto claro, Medium; se aclara al pasar
  el puntero y al pulsar.
- **Danger:** rojo suave con borde rojo al 45 %, para acciones destructivas.
- **Disabled:** vidrio tenue y texto apagado.
- **Focus:** anillo blanco de 2 px a 4 px del botón.

### Chips
- **Estado** (`chip`): píldora con el color del significado al 14 % de fondo
  y al 45 % de borde, texto de 13 px en ese color («en curso», «terminado»,
  «con errores»).
- **Pasos de instalación** (`step_chip`): hecho (✓ en verde), en curso (coral
  tintado), fallido (rojo), pendiente (tenue).

### Cards / Containers
- **Corner Style:** 22 px.
- **Background:** vidrio al 8 % con borde al 15 % y brillo superior.
- **Internal Padding:** 24 px (32 px en la tarjeta principal de Inicio).
- **Separadores:** líneas finas en vez de cajas dentro del panel.

### Inputs / Fields
- **Style:** campos de vidrio con radio 12 px.
- **Switch:** interruptor de 40 × 22 px, coral encendido; se usa en lugar de
  casillas.

### Navigation
- **Tabs:** pestañas píldora en la cabecera; la activa con fondo tintado.
  Solo iconos por debajo de 860 px.

### Logs
- **Registro** (`mono_log`): Geist Mono 12,5 px, 2 px entre líneas, solo se
  pintan las filas visibles y se pega al final mientras crece. Errores en rojo.
- «Detalles técnicos» plegado con el registro y «Copiar registro».

### Progress
- Barra de 10 px con radio 5 px, coral sobre vidrio.

### Failure
- Vidrio tintado de rojo, causa en palabras simples y «Reintentar».

## Do's and Don'ts

### Do:
- **Do** explicar estados y errores en palabras simples; los detalles técnicos
  van plegados.
- **Do** usar enlaces de texto para acciones secundarias («Ajustes de imagen ·
  Partidas»).
- **Do** pasar las acciones de una cabecera a una segunda fila cuando no
  caben.

### Don't:
- **Don't** usar mascota.
- **Don't** anidar paneles de vidrio.
- **Don't** usar franjas de color en un solo lado.
- **Don't** usar casillas de verificación; usa interruptores.
- **Don't** poner más de una píldora coral por pantalla.
