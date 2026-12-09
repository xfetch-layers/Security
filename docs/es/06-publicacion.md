# Publicación y controles del repositorio

## Revisión y reglas de ramas

Envía los cambios a `dev` mediante pull request. Protege `dev` y `main` con
rulesets que exijan pull requests, bloqueen force pushes y el borrado de ramas,
y requieran estas comprobaciones de GitHub Actions. Elige la integración de
Actions como origen esperado al configurar las reglas.

- `Inventory layer (ubuntu-latest)`
- `Inventory layer (macos-latest)`
- `Inventory layer (windows-latest)`
- `Stable Rust (Linux)`
- `RustSec audit`

Activa las reglas cuando estos nombres aparezcan en GitHub. Restringe las
actualizaciones de tags de release a los maintainers. Activa el reporte privado
de vulnerabilidades en la configuración del repositorio para que funcione el
enlace de [la política](../../SECURITY.md).

El workflow de CI audita cambios de dependencias y ejecuta una comprobación
semanal de avisos desde la rama por defecto. Dependabot apunta a `dev` para
actualizaciones rutinarias. Revisa por separado los commits de dependencias
fijadas por Git.

## Publicar una versión

1. Revisa los cambios auditados en `dev`. Actualiza juntos la versión del
   paquete, el lockfile, el manifiesto, la entrada de catálogo y el changelog
   al asignar una versión de release.
2. Abre un pull request de release de `dev` a `main` y espera sus checks. El
   catálogo central de XFetch lee el `index.json` de este repositorio desde
   `main`. Coordina ese merge como fecha de publicación del código.
3. Etiqueta el commit revisado en `main` con su versión exacta, por ejemplo
   `v0.1.0` para la versión `0.1.0`. Ejecuta **Build release artifacts** desde
   `main` con ese tag. El workflow prueba y compila el código etiquetado con
   Rust 1.100.1 y dependencias bloqueadas. Lánzalo mientras el tag apunte al
   commit actual de `main` para que la procedencia identifique el mismo commit.
4. Descarga los tres artefactos del workflow. Adjunta sus archivos y checksums
   a un GitHub Release del tag existente. Compara el commit del release con la
   procedencia registrada de cada archivo antes de publicar.
5. En una instalación limpia de XFetch, comprueba que
   `xfetch layer install security` resuelve la entrada del catálogo y que
   `xfetch security inventory --help` funciona.

La ruta por defecto del catálogo compila desde el repositorio de categoría. Usa
un archivo de release verificado cuando necesites comprobar la procedencia del
binario antes de instalarlo.

## Verificar e instalar un archivo de release

Verifica el archivo contra el repositorio oficial de GitHub antes de extraerlo.
Sustituye `REVIEWED_RELEASE_COMMIT_SHA` por el SHA completo del commit del tag
revisado.

```sh
gh attestation verify ./xfetch-layer-security-v0.1.0-x86_64-unknown-linux-gnu.tar.gz \
  --repo xfetch-layers/security \
  --signer-workflow xfetch-layers/security/.github/workflows/release.yml \
  --source-digest REVIEWED_RELEASE_COMMIT_SHA
tar -xzf xfetch-layer-security-v0.1.0-x86_64-unknown-linux-gnu.tar.gz
xfetch layer install ./xfetch-layer-security
```

Usa el archivo de tu plataforma y añade `.exe` al ejecutable extraído en
Windows. El checksum que acompaña a cada archivo también permite detectar
corrupción tras la descarga.
