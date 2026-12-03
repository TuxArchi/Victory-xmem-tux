# v0.4.2

Quita el último parche propio y evita dejar archivos con conflictos.

## Parches

- El fix de Series S de AMD ya está en el `main` oficial (`45591b0`), así que
  el parche `series-s.patch` sobraba.
- La línea NVIDIA ya no tenía parches desde v0.4.1.
- Ahora mismo el lanzador no aplica ningún parche: instala y actualiza el
  oficial tal cual.
- El motor de parches ya no acepta un merge a tres bandas con conflictos.
  Antes podía dejar `<<<<<<<` en `run.rs`; ahora revierte el árbol y devuelve
  el error, en vez de compilar un archivo a medias.

## Actualización desde v0.4.1

Si viste el error `series-s.patch ya no aplica`, el port ya está en el `main`
oficial y limpio. Abre v0.4.2 e instala o actualiza: no hay parche que aplicar.

## GPU

Se mantiene lo de v0.4.0/v0.4.1: cualquier AMD o NVIDIA se acepta, con avisos
y perfil de bajo consumo si está por debajo de lo probado.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
