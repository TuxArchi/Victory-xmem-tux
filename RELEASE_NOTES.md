# v0.6.0

Integración del menú mod Z-ROX en el lanzador, para usarlo en Linux con el Wine
del port.

## Menú Z-ROX

Nueva sección en **Ajustes → Menú Z-ROX**:

- **Activar menú**: inyecta Z-ROX al arrancar el juego.
- **Tecla del menú**: por defecto `F4`; admite `F2`, `Ctrl+F4`, `K`… y se
  escribe en `zrox.toml` junto a `victory.exe`.
- **Z-ROX.exe**: importa el `.exe` o el zip del mod. El lanzador no distribuye
  el mod; usa tu copia.

## Cómo funciona en Linux

- Z-ROX es un `.exe` de Windows. El lanzador lo ejecuta con el mismo Wine,
  `WINEPREFIX` y `env.sh` que el port, después de lanzar el juego (Z-ROX espera
  a que el juego abra).
- El mod lee su configuración de `zrox.toml` **junto a `victory.exe`**, no en la
  carpeta del dump. El lanzador la escribe conservando el resto de claves.
- El inyector escribe su salida en `local/run/zrox-inject.log`; el mod escribe
  `zrox.log` junto a `victory.exe`.
- Funciona con el juego ya abierto (el inyector espera) y también si se lanza
  antes.
- El lanzador puede cerrarse al jugar: el inyector va en su propia sesión.

## Límites

- Los cambios de tecla y de activación se aplican al **próximo arranque**. Para
  quitar Z-ROX de una partida abierta, usa **Unload Z-ROX** en su menú.
- `F5`–`F12` ya son atajos del trainer; el lanzador avisa si eliges uno para el
  menú.
- Probado con el mod Z-ROX del zip `Z-ROX_Mod_Menu.zip` sobre el port AMD y su
  Wine/Proton. El mod no se incluye en el AppImage.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
