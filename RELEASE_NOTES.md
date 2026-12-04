# v0.7.5

Corrige la ruta de `zrox.toml`: el trainer la lee en la carpeta del juego, no
junto a `victory.exe`.

## Qué pasaba

`zrox.log` del juego decía:

```
config: embedded 307 bytes, zrox.toml not found
action `menu` on F4
```

El launcher escribía `zrox.toml` junto a `victory.exe`, pero Z-ROX lo busca en
la carpeta del dump, junto a `game_scarlett_master.exe`. Por eso ignoraba la
tecla configurada (L, Ctrl+K…) y usaba F4.

## Corrección

- El launcher ahora escribe `zrox.toml` en la carpeta del juego.
- La tecla y `enabled` se aplican como antes, pero en el archivo correcto.
- El menú ya abrió en la partida actual con `menu = "L"`:

```
config: embedded 307 bytes, zrox.toml read
action `menu` on L
menu: on screen
menu: shown
```

## Estado de la partida

- Series X, sin FSR 4, perfil bajo.
- Z-ROX inyectado y menú abierto.
- El juego sigue corriendo.

No hace falta recompilar el port para este cambio: es solo del launcher.

## Verificación

- `cargo test` del launcher.
- `zrox.log` confirma la lectura del archivo y la tecla L.

```sh
sha256sum -c SHA256SUMS
```
