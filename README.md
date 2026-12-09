# xfetch security layer

[![CI on dev](https://github.com/xfetch-layers/security/actions/workflows/ci.yml/badge.svg?branch=dev&event=push)](https://github.com/xfetch-layers/security/actions/workflows/ci.yml?query=branch%3Adev+event%3Apush)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Offline system inventory, signed snapshots and report comparison for xfetch.

```bash
xfetch layer install security
xfetch security inventory --help
xfetch security metadata --help
```

## Features

| Command | Documentation | Description |
| --- | --- | --- |
| `xfetch security inventory` | [inventory](src/features/inventory/README.md) | Collect, sign, verify and compare offline system reports |
| `xfetch security metadata <FILE> [--json]` | [metadata](src/features/metadata/README.md) | Report file or directory metadata |

Each feature owns its help:

```bash
xfetch security inventory --help
xfetch security metadata --help
```

## Documentation

- [Documentation index](docs/README.md)
- English: [overview](docs/en/01-overview.md), [usage](docs/en/02-usage.md), [inventory and trust](docs/en/03-inventory-and-trust.md), [development](docs/en/04-development.md), [testing](docs/en/05-testing.md), [release](docs/en/06-release.md), [troubleshooting](docs/en/07-troubleshooting.md)
- Español: [visión general](docs/es/01-vision-general.md), [uso](docs/es/02-uso.md), [inventario y confianza](docs/es/03-inventario-y-confianza.md), [desarrollo](docs/es/04-desarrollo.md), [pruebas](docs/es/05-pruebas.md), [publicación](docs/es/06-publicacion.md), [solución de problemas](docs/es/07-solucion-de-problemas.md)

[Security policy](SECURITY.md) · [Changelog](CHANGELOG.md) · [License](LICENSE)
