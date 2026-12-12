# HTTP

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**HTTP** es el **idioma de la web**: las reglas con las que un cliente (navegador, app) y un servidor se envían **peticiones** y **respuestas**.

Una petición lleva un **método** (`GET`, `POST`, `DELETE`...), una **ruta** (`/gatos/1`), **cabeceras** (información extra, como `content-type: application/json`) y, a veces, un **cuerpo** con datos. La respuesta lleva un **código de estado** (`200`, `404`...), cabeceras y un cuerpo.

```text
GET /gatos/1 HTTP/1.1          →    HTTP/1.1 200 OK
                                    content-type: application/json

                                    {"id":1,"nombre":"Michi","edad":3}
```

Desde la terminal se prueba con `curl`: `curl -i localhost:3000/gatos/1`.

## Ejemplos

```http
POST /gatos HTTP/1.1
Content-Type: application/json

{"nombre": "Michi"}

HTTP/1.1 201 Created
Content-Type: application/json

{"id": 1, "nombre": "Michi"}
```

## Para profundizar

HTTP es un protocolo de aplicación, sin estado, basado en el modelo petición/respuesta. Una petición incluye método, URI, versión, cabeceras y un cuerpo opcional; una respuesta, un código de estado, cabeceras y un cuerpo.

- **Semántica de los métodos** (RFC 9110): `GET` (lectura, segura e idempotente), `POST` (crear o procesar, no idempotente), `PUT` (reemplazo completo, idempotente), `PATCH` (modificación parcial), `DELETE` (idempotente).
- **Idempotencia**: repetir la petición produce el mismo estado final. Es importante para los reintentos ante fallos de red.
- **Cabeceras clave**: `Content-Type`, `Accept`, `Authorization`, `Cache-Control`, `ETag`/`If-None-Match`.
- **Versiones**: HTTP/1.1 (texto, una petición en curso por conexión), HTTP/2 (binario y multiplexado) y HTTP/3 (sobre QUIC/UDP). `hyper`, la base de axum, implementa HTTP/1 y HTTP/2.
