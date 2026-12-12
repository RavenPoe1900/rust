# Claims

> Lección [44 · Autenticación con JWT](../../loco/lecciones/44-auth-jwt.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Los **claims** son los datos que lleva un JWT: afirmaciones sobre el usuario y el propio token. En Loco: `pid` (el identificador público del usuario) y `exp` (cuándo caduca, en segundos desde 1970). Cualquiera puede leerlos, así que nunca deben contener secretos. En un handler se leen con `auth.claims.pid`.

## Ejemplos

```json
{
  "pid": "4b9a6e2c-...",
  "exp": 1735689600
}
```

## Para profundizar

Los *claims* son las afirmaciones (pares clave–valor) del payload de un JWT. La RFC 7519 define *claims* registrados con semántica estándar:

- **`sub`** (sujeto), **`exp`** (expiración, en segundos Unix), **`iat`** (emisión), **`nbf`** (no válido antes de), **`iss`** (emisor), **`aud`** (audiencia) y **`jti`** (ID único, útil para revocar).
- **Claims propios**: datos de la aplicación (en Loco, `pid`: el identificador público del usuario, un UUID que evita exponer el `id` secuencial).
- **Verificación obligatoria**: firma, `exp` y, si se usan, `iss` y `aud`. Un token con una firma válida pero para otra audiencia no debe aceptarse.
- **Tamaño y contenido**: el token viaja en cada petición, así que se incluye lo mínimo. Nunca datos sensibles. Los roles incluidos en el token quedan desactualizados hasta que este expira.
