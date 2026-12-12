# Autenticación

> Lección [44 · Autenticación con JWT](../../loco/lecciones/44-auth-jwt.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Autenticación** es comprobar **quién eres**: por ejemplo, con email y contraseña. Si falla, la respuesta es `401 Unauthorized`. No hay que confundirla con la **autorización**, que decide **qué puedes hacer** una vez se sabe quién eres (si falla: `403 Forbidden`).

## Ejemplos

```text
Autenticación:  "¿Eres Ana?"           → 401 Unauthorized si no se sabe
Autorización:   "¿Puede Ana borrar?"   → 403 Forbidden si no puede
```

## Para profundizar

La autenticación (*authentication*, AuthN) verifica la identidad de quien hace una petición; la autorización (*authorization*, AuthZ) decide qué operaciones puede realizar esa identidad sobre qué recursos.

- **Factores**: algo que sabes (contraseña), algo que tienes (TOTP, llave física) y algo que eres (biometría). MFA combina varios.
- **Mecanismos en APIs**: sesiones con cookie (estado en el servidor), *tokens* firmados (JWT, sin estado), API keys (identidades de máquina) y delegación (OAuth2/OIDC).
- **Códigos HTTP**: un fallo de autenticación devuelve `401 Unauthorized` (con `WWW-Authenticate`); un fallo de autorización, `403 Forbidden`. Para no revelar la existencia de un recurso ajeno se puede responder `404`.
- **Buenas prácticas**: mensajes de error genéricos ("credenciales inválidas"), limitación de tasa en el login y comparaciones en tiempo constante.
