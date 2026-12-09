# Desarrollo

## Estructura de la capa

`security` es una capa nativa de XFetch con varias features independientes. El
protocolo no cambia: XFetch envía un `LayerRequest` y la capa devuelve un
`LayerDescription` o `LayerResponse` de `xfetch-layer-api`.

```text
src/main.rs                 Punto de entrada; llama a features::run()
src/features/mod.rs         Registro de features y única exportación de capa
src/features/feature.rs     Trait Feature compartido
src/features/layer.rs       Manejo de peticiones, despacho y describe()
src/features/registry.rs    Búsqueda de features
src/features/inventory/     Inventario offline y firmas de informes
src/features/metadata/      Metadatos de archivos y directorios
```

`main.rs` no contiene protocolo, parseo de argumentos ni lógica de features:

```rust
mod features;

fn main() {
    features::run();
}
```

`features/mod.rs` es la única exportación a nivel de capa. Declara los módulos
y construye el registro desde una lista:

```rust
declare_features!(inventory, metadata);
```

El macro expande las declaraciones de módulos y el slice `FEATURES` que usan
`registry.rs` y `layer.rs`.

## Contrato de feature

Cada feature implementa el trait interno `Feature`:

```rust
pub(crate) trait Feature: Sync {
    fn name(&self) -> &'static str;
    fn command(&self) -> clap::Command;
    fn run(&self, matches: &clap::ArgMatches, request: &LayerRequest)
        -> Result<String, String>;
    fn describe(&self) -> LayerCommand;
}
```

- `name` es el nombre del subcomando Clap, por ejemplo `inventory` o
  `metadata`.
- `command` define argumentos y ayuda.
- `run` ejecuta la feature con los argumentos parseados y la petición original,
  incluidos `cwd` y variables de entorno.
- `describe` aporta la entrada de comando que usan `xfetch security --help` y el
  descubrimiento.

`layer.rs` crea el comando superior, añade cada feature registrada, resuelve la
seleccionada y convierte el resultado en un `LayerResponse`. `describe()`
recoge los metadatos de comando del mismo registro.

## Añadir una feature

1. Crea `src/features/<name>/` e implementa la feature en su `mod.rs`.
2. Exporta un tipo de feature `pub(crate)` y un valor
   `pub(crate) static FEATURE`.
3. Implementa `Feature` para ese tipo.
4. Añade el nombre del módulo a `declare_features!` en
   `src/features/mod.rs`.

Ese es el único archivo compartido que cambia para una feature de comando
normal. No edites `src/main.rs`, `src/features/layer.rs` ni
`src/features/registry.rs`.

Añade crates nuevos a [Cargo.toml](../../Cargo.toml) y actualiza
[Cargo.lock](../../Cargo.lock). Si una feature necesita hooks compartidos,
extiende `layer.rs`; hoy `pre_fetch` y `post_render` devuelven una respuesta
vacía.

Mantén módulos, tests y documentación de la feature dentro de su carpeta.

## Flujo de un comando

1. XFetch escribe una petición de capa en stdin.
2. `layer.rs` la parsea con `parse_layer_request`.
3. Para `command`, Clap parsea el comando de la feature y sus argumentos.
4. `registry.rs` resuelve la feature por nombre.
5. `run` devuelve stdout como string o un error.
6. `layer.rs` escribe el `LayerResponse` final.

Para `describe`, `layer.rs` construye un `LayerDescription` desde el registro.

## Compilar y probar

El SDK de capas está fijado a una revisión Git y registrado en `Cargo.lock`.

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[CI](../../.github/workflows/ci.yml) prueba el inventario en Linux, macOS y
Windows, y audita el lockfile con RustSec. Consulta [Pruebas](05-pruebas.md) y
[Publicación](06-publicacion.md).
