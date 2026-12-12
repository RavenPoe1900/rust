# OAuth2

> Lección [57 · OAuth2: iniciar sesión con GitHub o Google](../../loco/lecciones/57-oauth2.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**OAuth2** es el estándar detrás de **"Iniciar sesión con GitHub/Google"**: el usuario demuestra quién es en el **proveedor**, y el proveedor se lo confirma a tu aplicación, que nunca ve su contraseña. En el flujo *authorization code*, tu app redirige al proveedor, el usuario acepta, vuelve con un `code` de un solo uso y tu **servidor** lo cambia por un token usando el `client_secret`, que nunca pasa por el navegador. En Loco: `cargo loco generate oauth github`.

## Ejemplos

```text
1. Usuario pulsa "Entrar con GitHub"
2. Tu app  → redirige a github.com/login/oauth/authorize?client_id=...
3. Usuario → inicia sesión en GitHub y acepta
4. GitHub  → redirige a tu-app.com/auth/callback?code=abc123
5. Tu servidor canjea el code por un access token y pide el perfil
6. Tu app crea o busca el usuario y le da su propio JWT
```

## Para profundizar

OAuth 2.0 (RFC 6749) es un marco de **autorización delegada**: permite que una aplicación obtenga acceso limitado (*scopes*) a recursos de un usuario en otro servicio sin conocer sus credenciales. **OpenID Connect** (OIDC) añade una capa de **autenticación** encima (el `id_token`), que es lo que realmente se usa para "Iniciar sesión con Google".

- **Roles**: *resource owner* (el usuario), *client* (tu aplicación), *authorization server* (Google o GitHub) y *resource server* (la API del proveedor).
- **Flujo recomendado**: *Authorization Code* con **PKCE**. El navegador recibe un `code` de un solo uso y el backend lo canjea por los tokens usando el `client_secret`, de modo que estos nunca pasan por el navegador.
- **Seguridad**: el parámetro `state` (contra CSRF), la verificación exacta de la `redirect_uri`, la validación del `id_token` (firma, `iss`, `aud`, `exp`) y solicitar los *scopes* mínimos.
- **Tras el login**: la aplicación vincula la identidad externa (proveedor + `sub`) con un usuario local y emite su propia sesión o JWT.
