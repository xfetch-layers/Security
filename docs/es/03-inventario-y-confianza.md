# Inventario y confianza

## Contenido del informe

Un informe incluye:

- la versión de XFetch;
- sistema operativo, arquitectura del proceso y versión del kernel o build de
  Windows;
- RAM total en bytes;
- el ID de distribución de Linux cuando está disponible.

Las medidas no disponibles se representan como `null`. Se omiten nombres de
host, cuentas de usuario, direcciones IP, números de serie y listas de procesos.

## Firmas

Las firmas son firmas OpenSSH separadas. El espacio de nombres es
`xfetch-inventory`. La verificación autentica los bytes del informe según tu
lista de confianza local, así que obtén las claves públicas por un canal
confiable.

Para firmar sin interacción con una clave cifrada, cárgala en `ssh-agent` y pasa
la clave pública asociada a `--key`.

Usa un shell que conserve los bytes de salida nativos al redirigir, como Bash o
PowerShell 7.4 o posterior.

## Versión 1 y versión 2

Los informes v1 siguen soportados. Para flotas, recoge un informe v2 con ID de
activo y hora de recogida firmados:

```bash
xfetch security inventory collect --asset-id fleet-01 > inventory.json
xfetch security inventory sign inventory.json --key ./inventory-key > inventory.sig
xfetch security inventory verify inventory.json --signature inventory.sig \
  --allowed-signers ./fleet-01.signers --identity fleet-01 \
  --asset-id fleet-01 --max-age-secs 86400
xfetch security inventory schema --version 2
```

Mantén el mapeo de IDs de activo a claves autorizadas fuera del informe.

## Revocación y frescura

Usa `--revoked-keys FILE` con verificación o comparación para aportar una lista
de revocación OpenSSH o un archivo de claves públicas revocadas. Elimina una
clave comprometida de la lista de confianza y mantén los datos de revocación al
día.

La edad máxima exige un ID de activo esperado y rechaza informes con fecha
futura. Se aplica a ambas entradas de una comparación. Los informes ligados a
un activo deben describir el mismo activo y ser cronológicos.

## Límites

- Informes y firmas: 16 KiB.
- Listas de confianza: 256 KiB.
- Archivos de revocación: 1 MiB.

## Privilegios

Las capas nativas se ejecutan con los privilegios del usuario actual y no están
en sandbox. Usa solo listas de confianza y claves que controles.

Consulta la [política de seguridad](../../SECURITY.md) para reportar
vulnerabilidades y revisar las suposiciones de confianza.
