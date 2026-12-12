# 57 · OAuth2: iniciar sesión con GitHub o Google

> **Lección no ejecutada en este repositorio.** Necesita credenciales reales de un proveedor (GitHub, Google) y la feature `auth_oauth`, que añade dependencias pesadas (el disco estaba casi lleno). Lo que se describe del generador de Loco sale de su código fuente (loco-gen 1.4); los pasos del flujo OAuth2 son los del estándar.

<!-- nav -->
[← 56 · Autenticación con API key](56-api-key.md) · [Índice](../../README.md#hoja-de-ruta) · [58 · Deploy con Docker →](58-deploy.md)
<!-- /nav -->

## Qué vas a aprender

- qué problema resuelve **"Iniciar sesión con GitHub/Google"**;
- qué es **OAuth2** y quién es quién: usuario, tu aplicación, el proveedor;
- el flujo **authorization code** paso a paso, con las URLs que se ven en el navegador;
- por qué el **`client_secret`** nunca pasa por el navegador y para qué sirve el **`state`**;
- qué genera **`cargo loco generate oauth github`** y qué te queda por hacer;
- cómo enlazar el usuario del proveedor con tu tabla `users`.

Usa lo visto en las lecciones [44](44-auth-jwt.md) (autenticación, tokens) y [38](../../samples/38-api-axum/README.md) (redirecciones, códigos 3xx).

---

## Conceptos desde cero

### 1. El problema: no quiero otra contraseña

Registrarse en cada web con otra contraseña es pesado para el usuario y arriesgado para ti (guardar contraseñas, recuperarlas, protegerlas). Muchas webs ofrecen **"Iniciar sesión con GitHub"** o **"con Google"**: el usuario demuestra quién es **en GitHub**, y GitHub se lo confirma a tu aplicación. Tu aplicación **nunca ve su contraseña de GitHub**.

**Analogía:** en un hotel, en vez de comprobar tú mismo la identidad de cada huésped, aceptas el pasaporte: confías en que el país que lo emitió ya comprobó quién es.

**OAuth2** es el estándar que define cómo se hace esa conversación entre tres partes:

| Parte | En el ejemplo |
|---|---|
| el **usuario** | Ana, con su navegador |
| tu **aplicación** (el *cliente*) | la tienda Loco |
| el **proveedor** (servidor de autorización) | GitHub |

Antes de nada, tu aplicación se **registra** en el proveedor (en GitHub: *Settings → Developer settings → OAuth Apps*) y recibe dos datos:
- **`client_id`**: el identificador público de tu aplicación;
- **`client_secret`**: una contraseña **de tu aplicación**, que solo conoce tu servidor.

Al registrarla indicas también la **callback URL**: la dirección de tu aplicación a la que GitHub devolverá al usuario.

### 2. El flujo "authorization code", paso a paso

```text
 Ana (navegador)              Tienda (tu servidor)                    GitHub
 ───────────────              ────────────────────                    ──────
 1. clic "Entrar con GitHub"
    GET /auth/github ───────▶
                              2. 302 → github.com/login/oauth/authorize
    ◀───────────────────────     ?client_id=...&redirect_uri=.../auth/github/callback
                                 &scope=read:user&state=XYZ
 3. GitHub muestra "¿Permitir a Tienda ver tu perfil?"  ─────────────────────▶
    Ana inicia sesión en GitHub (si no lo estaba) y acepta
 4. ◀────────────────────── 302 → tienda/auth/github/callback?code=ABC&state=XYZ ──
    GET /auth/github/callback?code=ABC&state=XYZ ─▶
                              5. ¿state == XYZ? (sí)
                                 POST github.com/login/oauth/access_token
                                   code=ABC + client_id + client_secret ───────▶
                                 ◀──────────────────────────── access_token ──
                              6. GET api.github.com/user (con el access_token) ─▶
                                 ◀────────────── {"id": 123, "login": "ana", ...}
                              7. busca o crea el usuario, abre la sesión
    ◀─────────────────────── 302 → página de inicio, ya conectada
```

1. Ana pulsa el botón; el navegador va a una ruta de **tu** aplicación.
2. Tu servidor la **redirige** a GitHub con tu `client_id`, la callback, los **permisos** que pides (`scope`) y un valor aleatorio **`state`**.
3. Ana ve **en github.com** (no en tu web) qué pides y acepta. Si tiene que escribir la contraseña, la escribe **en GitHub**.
4. GitHub la redirige a tu **callback** con un **`code`** (código de un solo uso, que caduca en minutos) y el mismo `state`.
5. Tu servidor comprueba el `state` y cambia el `code` por un **`access_token`**, en una petición **de servidor a servidor**, enviando el `client_secret`.
6. Con el `access_token`, tu servidor pide a GitHub los datos de Ana (id, nombre, email).
7. Tu aplicación busca o crea a Ana en su tabla `users` y le abre una sesión **suya** (una cookie o un JWT, lección 44).

### 3. Por qué tantos pasos: el secreto y el `state`

**¿Por qué un `code` y no el token directamente?** Todo lo que pasa por el navegador (las redirecciones de los pasos 2 y 4) se puede ver: en el historial, en extensiones, en los logs de un proxy. Por eso por el navegador solo pasa un `code` de un solo uso que **no sirve de nada sin el `client_secret`**. El cambio de `code` por token (paso 5) ocurre **entre tu servidor y GitHub**, y el `client_secret` **nunca llega al navegador**.

Consecuencia: el `client_secret` es como una contraseña. Va en variables de entorno, nunca en el código ni en el repositorio.

**¿Para qué el `state`?** Sin él, un atacante podría iniciar el flujo con **su** cuenta de GitHub, quedarse con el enlace de callback (con su `code`) y hacer que Ana lo abra: Ana acabaría conectada a la tienda **como el atacante**, y lo que hiciese (guardar una tarjeta, una dirección) quedaría en la cuenta del atacante. El `state` es un valor aleatorio que tu servidor genera, guarda en la sesión de Ana y comprueba a la vuelta: un callback que no trae **su** `state` se rechaza.

**OAuth2 y OpenID Connect.** OAuth2 nació para **autorizar** ("deja a esta app leer mis repositorios"), no para identificar. **OpenID Connect (OIDC)** es una capa encima que añade la identidad de forma estándar (un *ID token* con quién es el usuario). Google, Microsoft u Okta lo usan; GitHub usa OAuth2 y una llamada a su API para saber quién es.

### 4. En Loco: `cargo loco generate oauth github`

```bash
cargo loco generate oauth github
```

Según el código del generador, esto:
- activa la feature **`auth_oauth`** de Loco en `Cargo.toml`;
- crea **`src/controllers/oauth.rs`** y lo registra en `app.rs`;
- añade a la configuración un bloque `auth.oauth.providers.github` con `client_id` y `client_secret` leídos de las variables de entorno **`GITHUB_CLIENT_ID`** y **`GITHUB_CLIENT_SECRET`**, y una sección `session` (la cookie de sesión, firmada con `SESSION_SECRET` en producción);
- monta estas rutas:

| Ruta | Para qué |
|---|---|
| `GET` / `POST /auth/github` | paso 2: redirigir a GitHub |
| `GET /auth/github/callback` | pasos 4–7: recibir el `code`, cambiarlo, leer el usuario |
| `GET` / `POST /auth/sign_out` | cerrar la sesión |

Al terminar, el generador te recuerda: registra la app en GitHub con la callback **`<URL de tu app>/auth/github/callback`** y define `GITHUB_CLIENT_ID` y `GITHUB_CLIENT_SECRET`.

Admite `github`, `google` y proveedores genéricos (por ejemplo `okta`); para uno genérico añade además `authorize_url`, `token_url` y `userinfo_url`, que tendrás que rellenar con las del proveedor.

### 5. Lo que te toca escribir: `on_sign_in`

El controller generado tiene un único hueco, que se ejecuta en el paso 7, cuando el proveedor ya ha confirmado quién es el usuario:

```rust
pub struct OAuth;

#[async_trait]
impl OAuthHandler for OAuth {
    async fn on_sign_in(_ctx: &AppContext, identity: &Identity) -> Result<SignIn> {
        // TODO: buscar o crear el usuario a partir de `identity` y devolver su `pid`.
        Ok(SignIn::new(format!("{}:{}", identity.provider, identity.uid)))
    }
}

pub fn routes() -> Routes {
    oauth::routes::<OAuth>()
}
```

- `identity` trae lo que dijo el proveedor: `provider` ("github"), **`uid`** (su identificador en GitHub), y datos como el `email`, el `login` y si el email está verificado (`email_verified`).
- Lo que devuelvas en `SignIn::new(...)` se guarda en la sesión. En cualquier handler se lee con el extractor `CurrentUser<String>`.

**Enlazar con tu tabla `users`.** Lo normal es buscar un usuario con ese `(provider, uid)` y, si no existe, crearlo, y devolver su `pid`. El comentario del propio generador da dos avisos importantes:
- Identifica a la persona por **`(provider, uid)`**, no por el email ni el `login`: esos **pueden cambiar**.
- Usa el email para enlazar con una cuenta existente **solo si `email_verified == Some(true)`**. Si no, alguien podría crear una cuenta en un proveedor con el email de otra persona y quedarse con su cuenta en tu tienda.

Para rechazar un inicio de sesión (por ejemplo, solo admites emails de tu empresa), devuelve `Err(Error::Unauthorized(..))`.

---

## Qué hay en el código

Esta lección **no tiene código en `loco/tienda`**: no se ejecutó el generador.

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Seguir el diagrama de la sección 2 iniciando sesión con GitHub en cualquier web y mirando las URLs de la barra de direcciones | `client_id`, `redirect_uri`, `scope`, `state`, `code` |
| 🟡 Intermedio | En un proyecto con espacio en disco: `cargo loco generate oauth github`, registrar la app en GitHub, exportar las variables y abrir `/auth/github` | El flujo completo (secciones 4 y 5) |
| 🔴 Avanzado | Implementar `on_sign_in` buscando o creando el usuario por `(provider, uid)`, con una columna nueva en `users` | Enlazar cuentas de forma segura (sección 5) |

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `passport-github2` + `@nestjs/passport` | feature `auth_oauth` + `cargo loco generate oauth github` |
| `GitHubStrategy` con `validate(accessToken, refreshToken, profile)` | `OAuthHandler::on_sign_in(ctx, identity)` |
| `@UseGuards(AuthGuard('github'))` en `/auth/github` y en el callback | rutas montadas por `oauth::routes::<OAuth>()` |
| `req.user` | extractor `CurrentUser<...>` |
| `clientID` / `clientSecret` en la estrategia | `auth.oauth.providers.github` en la config, desde variables de entorno |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| GitHub muestra *"The redirect_uri is not associated with this application"* | La callback registrada en GitHub no coincide exactamente | Registrar `<URL de tu app>/auth/github/callback`, con el mismo protocolo y puerto |
| El `client_secret` acaba en el repositorio | Escrito en el YAML | Variable de entorno (`GITHUB_CLIENT_SECRET`) |
| Dos cuentas para la misma persona, o una cuenta "robada" | Se identifica por email | Identificar por `(provider, uid)`; email solo si está verificado |
| Un usuario cambia su nombre en GitHub y "pierde" la cuenta | Se usaba el `login` como identificador | Usar el `uid` |
| `code` inválido o caducado | El `code` es de un solo uso y dura minutos | Repetir el flujo desde el principio |

## Cómo funciona por dentro

**Redirecciones HTTP.** Los pasos 2 y 4 son respuestas **302** con una cabecera `Location`: el navegador va solo a la nueva dirección. Toda la "conversación" entre tu web y GitHub a través del navegador son redirecciones con parámetros en la URL.

**Dos canales.** El canal **del navegador** (pasos 2–4) es visible y no se puede confiar en él: por eso solo lleva el `code` y el `state`. El canal **de servidor a servidor** (pasos 5–6) es privado y es el único que lleva el `client_secret` y el `access_token`.

**Después del login, la sesión es tuya.** OAuth solo sirve para saber quién es la persona. A partir del paso 7, tu aplicación usa su propia sesión (una cookie firmada en el controller generado); no hace falta volver a preguntar a GitHub en cada petición.

## Resumen

- **OAuth2** permite que un usuario inicie sesión en tu aplicación demostrando quién es en un **proveedor** (GitHub, Google), sin darte su contraseña.
- Tu aplicación se registra en el proveedor: **`client_id`** (público) y **`client_secret`** (secreto, solo en el servidor) + **callback URL**.
- Flujo *authorization code*: redirigir al proveedor → el usuario acepta → vuelve con un **`code`** → tu servidor lo cambia por un **token** con el `client_secret` → pide los datos del usuario → abre su sesión.
- El **`state`** evita que alguien te haga entrar con su cuenta.
- En Loco: **`cargo loco generate oauth github`** monta `/auth/github`, `/auth/github/callback` y `/auth/sign_out`; tú escribes **`on_sign_in`**, identificando al usuario por **`(provider, uid)`**.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[OAuth2](../../glosario/57-oauth2/oauth2.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 56 · Autenticación con API key](56-api-key.md) · [Índice](../../README.md#hoja-de-ruta) · [58 · Deploy con Docker →](58-deploy.md)
<!-- /nav -->
