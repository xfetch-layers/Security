# Visión general

`security` es una capa nativa opcional de
[XFetch](https://github.com/xfetch-cli/xfetch). Recoge un inventario del sistema
sin conexión, firma instantáneas con OpenSSH, verifica firmas, compara dos
instantáneas firmadas e informa metadatos de archivos y directorios.

## Plataformas y requisitos

- Linux, macOS y Windows.
- XFetch 1.0.5 o posterior con soporte de capas nativas.
- Firma y verificación: OpenSSH 8.1 o posterior en una entrada absoluta del
  `PATH`.
- La instalación desde catálogo no necesita Rust. Compilar desde fuente
  requiere Rust 1.97 o posterior.
- El inventario funciona sin conexión tras la instalación. Una compilación
  desde fuente puede descargar dependencias.

## Instalación

Desde el catálogo:

```bash
xfetch layer install security
xfetch security inventory --help
```

Desde fuente:

```bash
git clone --branch dev --single-branch https://github.com/xfetch-layers/security.git security
cd security
cargo build --release --locked
xfetch layer install ./target/release/xfetch-layer-security
```

En Windows, añade `.exe` a la ruta del binario.

## Comandos

| Comando | Propósito |
| --- | --- |
| `xfetch security inventory` | Recoge el inventario y lo imprime como JSON |
| `xfetch security inventory collect --asset-id <ID>` | Recoge un informe v2 ligado a un activo |
| `xfetch security inventory sign <FILE> --key <KEY>` | Genera una firma OpenSSH separada |
| `xfetch security inventory verify <FILE>` | Verifica la firma contra firmantes permitidos |
| `xfetch security inventory compare <BEFORE> <AFTER>` | Compara dos informes verificados |
| `xfetch security inventory schema --version <N>` | Muestra el esquema del informe |
| `xfetch security metadata <FILE> [--json]` | Metadatos de archivo o directorio |

## Documentos relacionados

- [Uso](02-uso.md)
- [Inventario y confianza](03-inventario-y-confianza.md)
- [Desarrollo](04-desarrollo.md)
- [Pruebas](05-pruebas.md)
- [Publicación](06-publicacion.md)
- [Solución de problemas](07-solucion-de-problemas.md)
