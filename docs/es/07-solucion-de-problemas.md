# Solución de problemas

## `unknown command or layer 'security'`

Instala la capa desde el catálogo:

```bash
xfetch layer install security
xfetch security inventory --help
```

Si ya está instalada, revisa `xfetch layer list` y usa el nombre exacto. El
nombre de catálogo, manifiesto y binario es `security` en minúsculas.

## OpenSSH no existe o es antiguo

Firma y verificación necesitan OpenSSH 8.1 o posterior en una entrada absoluta
del `PATH`. Comprueba `ssh -V` y el `PATH` del shell. Compilar desde fuente no
necesita OpenSSH para recoger inventario, pero sí para firmar.

## La verificación de firma falla

Verifica los bytes originales. Un salto de línea final o el reformateo del
editor cambia el contenido firmado aunque los valores JSON parezcan iguales.
Usa Bash o PowerShell 7.4 o posterior para que la redirección conserve la salida
nativa.

Confirma que `--allowed-signers` contiene la clave pública de firma y que
`--identity` coincide con la entrada. Para claves cifradas, usa `ssh-agent` y
pasa la clave pública asociada a `--key`.

## Se rechazan informes ligados a un activo

Las comprobaciones v2 requieren el `--asset-id` esperado. La comparación también
exige que ambos informes describan el mismo activo y estén en orden
cronológico. `--max-age-secs` rechaza informes con fecha futura y los más
antiguos que el límite.

## Errores de clave revocada

Pasa los datos de revocación actuales con `--revoked-keys` y elimina las claves
comprometidas de la lista de confianza. Mantén la revocación al día para
verificación y comparación.

## Límites de tamaño

Los informes y firmas están limitados a 16 KiB, las listas de confianza a
256 KiB y los archivos de revocación a 1 MiB. Divide o regenera los datos
demasiado grandes en vez de truncarlos.

## Windows

Añade `.exe` a la ruta del binario instalado. Usa PowerShell 7.4 o posterior al
redirigir firmas o salida de informes.

## Privilegios de capas nativas

Las capas nativas se ejecutan con los privilegios de tu usuario y no están en
sandbox. Instala solo capas y claves de confianza que controles. Consulta la
[política de seguridad](../../SECURITY.md).
