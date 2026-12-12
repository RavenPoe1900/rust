# CORS

> Lección [53 · Middlewares](../../loco/lecciones/53-middlewares.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**CORS** (*Cross-Origin Resource Sharing*) es el mecanismo con el que un servidor indica **qué otros orígenes** (protocolo + dominio + puerto) pueden leer sus respuestas desde el navegador. Sin él, el navegador bloquea que el JavaScript de `http://localhost:3000` lea la API de `http://localhost:5150`. Lo hace cumplir el **navegador**, no el servidor: `curl` lo ignora. En Loco se configura en `server.middlewares.cors.allow_origins`.

## Ejemplos

```yaml
# config/development.yaml
server:
  middlewares:
    cors:
      enable: true
      allow_origins: ["http://localhost:3000"]
      allow_methods: ["GET", "POST", "PUT", "DELETE"]
```

```http
Access-Control-Allow-Origin: http://localhost:3000
```

## Para profundizar

CORS (*Cross-Origin Resource Sharing*) es un mecanismo del navegador que relaja la **Same-Origin Policy**: por defecto, el JavaScript de un origen (esquema + host + puerto) no puede leer respuestas de otro origen salvo que el servidor lo autorice con cabeceras `Access-Control-*`.

- **Preflight**: para peticiones "no simples" (métodos distintos de GET/POST/HEAD, cabeceras como `Authorization`, o `Content-Type: application/json`), el navegador envía antes una petición `OPTIONS` y solo continúa si la respuesta lo permite.
- **Cabeceras clave**: `Access-Control-Allow-Origin`, `-Allow-Methods`, `-Allow-Headers`, `-Allow-Credentials` y `-Max-Age` (caché del *preflight*).
- **Seguridad**: CORS **no** protege al servidor (curl o un backend lo ignoran); protege a los usuarios frente a sitios maliciosos que usan su sesión. `Allow-Origin: *` es incompatible con credenciales; con cookies hay que listar los orígenes de forma explícita.
- **Error típico**: reflejar cualquier `Origin` recibido junto con `Allow-Credentials: true` equivale a no tener protección.
