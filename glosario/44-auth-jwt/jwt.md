# JWT

> Lección [44 · Autenticación con JWT](../../loco/lecciones/44-auth-jwt.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **JWT** (*JSON Web Token*) es un texto que el servidor entrega al iniciar sesión y que el cliente envía en cada petición (`Authorization: Bearer <token>`) para demostrar quién es. Tiene tres partes separadas por puntos: **cabecera**, **datos** (claims) y **firma**. Los datos se pueden leer (solo están codificados en base64), pero no se pueden modificar: la firma, hecha con una clave secreta del servidor, dejaría de coincidir.

## Ejemplos

```http
GET /api/productos HTTP/1.1
Authorization: Bearer eyJhbGciOiJIUzUxMiJ9.eyJwaWQiOiIxMjMiLCJleHAiOjE3MDB9.firma...
```

```rust
// en Loco, pedir el extractor obliga a llevar un token válido (si no, 401)
async fn mi_perfil(auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_pid(&ctx.db, &auth.claims.pid).await?;
    format::json(user)
}
```

## Para profundizar

Un JWT (*JSON Web Token*, RFC 7519) es un token compacto y autocontenido con tres partes codificadas en base64url y separadas por puntos: **cabecera** (algoritmo, p. ej. `HS512` o `RS256`), **payload** (*claims*) y **firma**. El servidor verifica la firma y la expiración sin consultar ningún almacenamiento (autenticación *stateless*).

- **Integridad, no confidencialidad**: el contenido es legible por cualquiera; la firma solo impide modificarlo. Para cifrarlo existe JWE.
- **Algoritmos**: simétricos (HMAC, un único secreto compartido) o asimétricos (RSA/ECDSA, se firma con la clave privada y se verifica con la pública, útil cuando varios servicios verifican). Hay que fijar el algoritmo esperado al verificar (ataque `alg: none`).
- **Revocación**: al ser *stateless*, un token es válido hasta que expira. Se mitiga con expiraciones cortas y *refresh tokens*, o con listas de revocación.
- **Transporte**: cabecera `Authorization: Bearer <token>` y siempre sobre HTTPS. En navegadores, guardarlo en `localStorage` lo expone a XSS; una cookie `HttpOnly` es más segura.
