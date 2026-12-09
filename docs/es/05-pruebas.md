# Pruebas

## Comprobaciones locales

Ejecuta lo mismo que CI antes de abrir un pull request:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

La suite cubre el inventario, la verificación y comparación de firmas, el
comportamiento de metadatos y el parseo de argumentos. Añade tests junto a la
feature dentro de `src/features/<name>/`.

## CI

El workflow de [.github/workflows/ci.yml](../../.github/workflows/ci.yml)
ejecuta:

- la capa de inventario en `ubuntu-latest`, `macos-latest` y `windows-latest`;
- comprobaciones de Rust estable en Linux;
- auditoría RustSec del lockfile y de los cambios de dependencias;
- una comprobación semanal de avisos desde la rama por defecto.

El trabajo de features debe pasar todo antes de mergear.

## Validación de release

El workflow de release prueba y compila el código etiquetado con Rust 1.100.1 y
dependencias bloqueadas para los tres archivos de destino. Antes de publicar,
compara el commit del release con la procedencia registrada para cada archivo.

Consulta [Publicación](06-publicacion.md) para la lista de comprobación y los
comandos de verificación de archivos.
