# v0.4.1

Mantiene el soporte de GPU de v0.4.0 y retira los parches que NVIDIA ya aceptó.

## Parches

- Los PRs de NVIDIA están fusionados upstream: Series S
  ([#5](https://github.com/CrumbleCode/VIctory-xmem-Nvidia/pull/5)) y permiso de
  ejecución de `tools/doctor.sh`
  ([#6](https://github.com/CrumbleCode/VIctory-xmem-Nvidia/pull/6)).
- La línea NVIDIA ya no aplica ningún parche del lanzador.
- Solo queda el fix de Series S de AMD
  ([#291](https://github.com/lobomfz/VIctory-xmem/pull/291)), todavía en
  revisión.
- La CI de parches vuelve a verde: el parche NVIDIA ya no aplicaba contra el
  `main` nuevo porque el cambio está en el propio oficial.

## GPU

Se mantiene lo de v0.4.0: cualquier AMD o NVIDIA se acepta, con avisos y perfil
de bajo consumo si está por debajo de lo probado.

## Verificación

```sh
sha256sum -c SHA256SUMS
```
