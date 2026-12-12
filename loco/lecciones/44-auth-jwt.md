# 44 · Autenticación con JWT

> Código de la lección: [tienda/src/controllers/perfil.rs](../tienda/src/controllers/perfil.rs) · [tienda/src/controllers/auth.rs](../tienda/src/controllers/auth.rs) (generado) · [tienda/src/models/users.rs](../tienda/src/models/users.rs)
> Probar (con el servidor arrancado): los `curl` de la sección 4.

<!-- nav -->
[← 43 · Validación de peticiones](43-validacion.md) · [Índice](../../README.md#hoja-de-ruta) · [45 · Seeds y fixtures →](45-seeds-fixtures.md)
<!-- /nav -->

## Qué vas a aprender

- la diferencia entre **autenticación** y **autorización**;
- cómo se guarda una contraseña de forma segura: **hash** con Argon2;
- qué es un **token** y, en concreto, un **JWT**: sus tres partes y qué garantiza la firma;
- el flujo completo: **registrarse → iniciar sesión → usar el token**;
- cómo se protege una ruta en Loco: pedir **`auth::JWT`** en el handler;
- qué rutas de autenticación trae Loco ya hechas.

Usa lo visto en las lecciones [38](../../samples/38-api-axum/README.md) (extractores, cabeceras, códigos de estado) y [41](41-modelos-migraciones.md) (modelos).

---

## Conceptos desde cero

### 1. Autenticación y autorización

Son dos preguntas distintas:

| | Pregunta | Ejemplo | Si falla |
|---|---|---|---|
| **Autenticación** | **¿Quién eres?** | iniciar sesión con email y contraseña | `401 Unauthorized` |
| **Autorización** | **¿Puedes hacer esto?** | solo un administrador puede borrar productos | `403 Forbidden` |

Primero se autentica (saber quién es) y después se autoriza (decidir qué puede hacer). Esta lección trata la **autenticación**.

**Analogía:** en un hotel, enseñar el DNI en recepción es autenticarte. Que tu tarjeta abra tu habitación pero no la de otro es la autorización.

### 2. Nunca guardar la contraseña: el hash

Si la base de datos guardase las contraseñas tal cual y alguien la robase, tendría las contraseñas de todos (y mucha gente repite contraseña en otros sitios).

Por eso se guarda un **hash**: el resultado de pasar la contraseña por una función **de un solo sentido**. Desde la contraseña se calcula el hash, pero desde el hash **no** se puede recuperar la contraseña. Para comprobar un login, se calcula el hash de lo que escribe el usuario y se compara.

Loco usa **Argon2**, un algoritmo de hash diseñado para contraseñas: es **lento a propósito** (y gasta memoria), para que probar millones de contraseñas sea muy caro para un atacante.

```rust
use loco_rs::hash;

fn main() {
    let a = hash::hash_password("12341234").unwrap();
    let b = hash::hash_password("12341234").unwrap();
    println!("{a}\n{b}");
    println!("iguales: {}", a == b);
    println!("correcta: {}", hash::verify_password("12341234", &a));
    println!("incorrecta: {}", hash::verify_password("1234", &a));
}
```

```text
$argon2id$v=19$m=19456,t=2,p=1$scLbzscfmy2fcwgm6OZB/A$CWK3d5pf8qRXsUgrqXp70wjXpDoihdWYpMywt+bMMtM
$argon2id$v=19$m=19456,t=2,p=1$D0FcGcAdkhq3b6+MVyRUAw$9WiKMWpPBB4eJm0DF18MkmTuwiZpH8PhfR8kcGUpJ98
iguales: false
correcta: true
incorrecta: false
```

**La misma contraseña da hashes distintos.** Cada hash lleva una **sal** (*salt*): unos bytes aleatorios mezclados con la contraseña. Así, dos usuarios con la misma contraseña tienen hashes distintos, y un atacante no puede usar tablas precalculadas. El texto del hash guarda todo lo necesario para comprobarlo después:

```text
$argon2id $v=19 $m=19456,t=2,p=1 $scLbzscfmy2fcwgm6OZB/A $CWK3d5pf8q...
 algoritmo versión  coste (memoria,   la sal               el hash
                    vueltas, hilos)
```

Es lo que hay en la columna `password` de la tabla `users`:

```text
leccion26@example.com | $argon2id$v=19$m=19456,t=2,p=1$AZIUG1SHs...
```

### 3. Tokens y JWT

Después del login, el servidor tiene que **recordar quién eres** en cada petición siguiente. HTTP no recuerda nada entre peticiones, así que el cliente tiene que demostrar en **cada** petición quién es. Para eso, al hacer login el servidor le entrega un **token**: un texto que el cliente envía en cada petición en la cabecera `Authorization`.

**Analogía:** la pulsera de un festival. Enseñas la entrada una vez en la puerta (login) y te ponen la pulsera (token). Después, en cada barra solo miran la pulsera.

Un **JWT** (*JSON Web Token*) es un tipo de token con **tres partes** separadas por puntos:

```text
eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzUxMiJ9.eyJwaWQiOiJiNjY4N2UxMC1jYjg3...LCJleHAiOjE3OTc2MTQ3ODd9.Vc85WCvGchAuTKwPR1Sw9A9...
└──────────── cabecera ─────────────┘ └──────────────────── datos (payload) ───────────────────┘ └──── firma ────┘
```

Las dos primeras partes son JSON codificado en **base64** (una forma de escribir bytes con letras y números). **No están cifradas**: cualquiera puede leerlas. Descodificadas:

```text
cabecera: {"typ":"JWT","alg":"HS512"}
datos:    {"pid":"b6687e10-cb87-4151-b5ee-3fbff0ae3475","exp":1797614794}
```

- `alg: HS512`: el algoritmo de la firma.
- **`pid`**: el identificador público del usuario (un UUID; no es el `id` numérico de la tabla).
- **`exp`**: cuándo caduca, en segundos desde 1970. Loco usa 7 días (`expiration: 604800` en la config).

A los datos del token se les llama **claims** ("afirmaciones": "este es el usuario b668...", "caduca en tal fecha").

**La firma es lo que lo hace seguro.** El servidor calcula la firma a partir de la cabecera, los datos y una **clave secreta** que solo él conoce (`auth.jwt.secret` en `config/development.yaml`). Si alguien cambia un solo carácter de los datos (por ejemplo, pone el `pid` de otro usuario), la firma ya no coincide y el servidor rechaza el token. Nadie puede fabricar un token válido sin la clave.

Consecuencias:
- **No pongas secretos en el token**: se lee sin la clave.
- **La clave secreta es crítica**: con ella se pueden fabricar tokens de cualquier usuario. En producción va en una variable de entorno, nunca en el repositorio.
- El servidor **no guarda** los tokens: solo comprueba la firma y la fecha. Por eso un JWT no se puede "cerrar sesión" en el servidor antes de que caduque (salvo con listas de tokens revocados).

### 4. El flujo completo

**1. Registrarse** (`POST /api/auth/register`): crea el usuario guardando el hash de la contraseña.

```text
$ curl -X POST localhost:5150/api/auth/register -H 'content-type: application/json' \
       -d '{"name":"leccion26","email":"leccion26@example.com","password":"12341234"}'
null   [200]
```

La respuesta es `null` **siempre**, incluso si el email ya existe. Es intencionado: si respondiese "ese email ya está registrado", cualquiera podría averiguar qué emails tienen cuenta.

**2. Iniciar sesión** (`POST /api/auth/login`): comprueba la contraseña y devuelve el token.

```text
$ curl -X POST localhost:5150/api/auth/login -H 'content-type: application/json' \
       -d '{"email":"leccion26@example.com","password":"12341234"}'
{"token":"eyJ0eXAiOiJKV1Qi...","pid":"b6687e10-cb87-4151-b5ee-3fbff0ae3475","name":"leccion26","is_verified":false}   [200]

$ curl ... -d '{"email":"leccion26@example.com","password":"mala"}'
{"error":"unauthorized","description":"You do not have permission to access this resource"}   [401]

$ curl ... -d '{"email":"noexiste@example.com","password":"x"}'
{"error":"unauthorized","description":"You do not have permission to access this resource"}   [401]
```

Contraseña mala y email inexistente dan **la misma respuesta**, por el mismo motivo que antes.

**3. Usar el token**: en cada petición, en la cabecera `Authorization: Bearer <token>` (*bearer* = "portador": quien lleva el token).

```text
$ curl localhost:5150/api/perfil/yo -H "Authorization: Bearer $TOKEN"
{"email":"leccion26@example.com","nombre":"leccion26"}   [200]

$ curl localhost:5150/api/perfil/yo
{"error":"unauthorized","description":"You do not have permission to access this resource"}   [401]

$ curl localhost:5150/api/perfil/yo -H "Authorization: Bearer ${TOKEN}x"     # token alterado
{"error":"unauthorized","description":"You do not have permission to access this resource"}   [401]
```

### 5. Proteger una ruta: pedir `auth::JWT`

En Loco, una ruta se protege **pidiendo un extractor de autenticación** en el handler. Si la petición no trae un token válido, el extractor falla, Loco responde **401** y **el handler no se ejecuta**.

```rust
/// Solo comprueba el token: no consulta la base de datos.
#[debug_handler(state = AppContext)]
async fn claims(auth: auth::JWT) -> Result<Response> {
    format::json(json!({ "pid": auth.claims.pid }))
}

/// Comprueba el token Y carga el usuario de la base de datos.
#[debug_handler(state = AppContext)]
async fn yo(auth: auth::JWTWithUser<users::Model>) -> Result<Response> {
    format::json(json!({ "nombre": auth.user.name, "email": auth.user.email }))
}
```

```text
$ curl localhost:5150/api/perfil/claims -H "Authorization: Bearer $TOKEN"
{"pid":"b6687e10-cb87-4151-b5ee-3fbff0ae3475"}   [200]
```

| Extractor | Qué te da | Consulta la base de datos |
|---|---|---|
| `auth::JWT` | `auth.claims.pid` (y el resto de claims) | no: es muy rápido |
| `auth::JWTWithUser<users::Model>` | `auth.user`: el usuario completo | sí, una consulta por petición |

Usa `JWT` si solo necesitas saber **quién** es, y `JWTWithUser` si necesitas sus datos. `JWTWithUser` además falla (401) si el usuario se ha borrado aunque el token siga siendo válido.

**Es imposible olvidarse de comprobar.** Si el handler recibe `auth: auth::JWT`, el compilador garantiza que solo se ejecuta con un token válido: no hay un "guard" aparte que se pueda quedar sin poner.

`#[debug_handler(state = AppContext)]`: estos handlers no piden `State(ctx)`, pero el extractor necesita la configuración (para la clave secreta). Hay que indicar el tipo de estado para que `debug_handler` compile.

### 6. Lo que Loco trae hecho: `controllers/auth.rs`

Al crear el proyecto con autenticación, Loco genera el modelo `users`, su migración y estas rutas:

| Ruta | Para qué |
|---|---|
| `POST /api/auth/register` | registrarse (envía un email de bienvenida y verificación, lección 50) |
| `GET /api/auth/verify/{token}` | verificar el email con el enlace del correo |
| `POST /api/auth/resend-verification-mail` | reenviar ese correo |
| `POST /api/auth/login` | iniciar sesión → token |
| `GET /api/auth/current` | datos del usuario del token |
| `POST /api/auth/forgot` | "olvidé mi contraseña": envía un enlace por email |
| `POST /api/auth/reset` | poner una contraseña nueva con el token del enlace |
| `POST /api/auth/magic-link` y `GET /api/auth/magic-link/{token}` | entrar sin contraseña, con un enlace por email |

El login, por dentro (resumido):

```rust
async fn login(State(ctx): State<AppContext>, Json(params): Json<LoginParams>) -> Result<Response> {
    let Ok(user) = users::Model::find_by_email(&ctx.db, &params.email).await else {
        return unauthorized("Invalid credentials!");
    };
    if !user.verify_password(&params.password) {          // compara con el hash Argon2
        return unauthorized("unauthorized!");
    }
    let jwt_secret = ctx.config.get_jwt_config()?;         // la clave y la caducidad de la config
    let token = user.generate_jwt(&jwt_secret.secret, jwt_secret.expiration)
        .or_else(|_| unauthorized("unauthorized!"))?;
    format::json(LoginResponse::new(&user, &token))
}
```

En este proyecto, un usuario **sin verificar** (`is_verified: false`) puede iniciar sesión. Si quieres exigir la verificación, añade la comprobación en `login`.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Registrarse, iniciar sesión y llamar a `/api/perfil/claims` con el token | El flujo completo y el extractor `auth::JWT` (secciones 4 y 5) |
| 🟡 Intermedio | Llamar a `/api/perfil/yo`; pegar el token en jwt.io o descodificarlo con `base64 -d` | `JWTWithUser` y las tres partes del JWT (secciones 3 y 5) |
| 🔴 Avanzado | Leer `register`, `login` y `forgot` en [controllers/auth.rs](../tienda/src/controllers/auth.rs) y `hash_password` en [models/users.rs](../tienda/src/models/users.rs) | Hash, generación del token y el resto del flujo (secciones 2 y 6) |

**Del código, lo que no se ha explicado arriba:**
- `/api/perfil/integracion` usa `auth::ApiToken`: autenticación con una clave para programas, no para personas (lección 56).
- `models/users.rs` tiene métodos como `find_by_email`, `find_by_pid`, `create_with_password` y `generate_jwt`: son buscadores y lógica del modelo, como los de la lección 41.
- `AuthMailer::send_welcome` envía el correo de bienvenida (lección 50).

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `@nestjs/passport` + `passport-jwt` | `auth::JWT`, incluido |
| `@UseGuards(JwtAuthGuard)` | pedir `auth: auth::JWT` en el handler |
| `@Req() req` → `req.user` | `auth::JWTWithUser<users::Model>` → `auth.user` |
| `JwtService.sign(payload)` | `user.generate_jwt(secret, expiration)` |
| `bcrypt.hash` / `bcrypt.compare` | `hash::hash_password` / `hash::verify_password` (Argon2) |
| `JWT_SECRET` en `.env` | `auth.jwt.secret` en `config/*.yaml` (en producción, desde una variable de entorno) |
| `UnauthorizedException` | `unauthorized("...")` → 401 |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `401` con un token recién obtenido | Falta `Bearer ` delante, o el token está cortado | `-H "Authorization: Bearer <token completo>"` |
| `401` tras unos días | El token caducó (`exp`) | Volver a iniciar sesión |
| `401` tras reiniciar con otra config | Cambió `auth.jwt.secret`: los tokens viejos ya no tienen firma válida | Volver a iniciar sesión |
| El handler no compila con `debug_handler` | No pide `State` y `debug_handler` no sabe el tipo de estado | `#[debug_handler(state = AppContext)]` |
| Datos sensibles visibles en el token | El payload solo está codificado, no cifrado | No poner secretos en los claims |
| La clave JWT está en el repositorio | Está escrita en `config/*.yaml` | En producción, leerla de una variable de entorno |

## Cómo funciona por dentro

**La firma HS512.** `HS512` es un HMAC con SHA-512: una función que mezcla el texto `cabecera.datos` con la clave secreta y produce la firma. Al recibir un token, Loco recalcula la firma con su clave y la compara con la del token; si no coinciden (datos alterados o clave distinta), lo rechaza. Después comprueba que `exp` no haya pasado.

**Sin sesiones en el servidor.** El servidor no guarda una lista de usuarios conectados: todo lo necesario va en el token. Por eso escala fácilmente (cualquier servidor con la misma clave puede validarlo), pero no se puede invalidar un token antes de su `exp` sin añadir algo más (una lista de revocados, o tokens de corta duración con renovación).

**Argon2 es lento a propósito.** Comprobar una contraseña tarda decenas de milisegundos y usa unos 19 MB de memoria (`m=19456` KiB). Para un usuario que inicia sesión es imperceptible; para un atacante que quiere probar miles de millones de contraseñas, es un muro.

**El extractor es el guardia.** `auth::JWT` implementa el trait de extractor de axum (`FromRequestParts`): lee la cabecera, valida el token y, si falla, devuelve un error que se convierte en el 401. axum ejecuta los extractores antes del handler, así que el handler nunca ve una petición sin autenticar.

## Resumen

- **Autenticación** = quién eres (401 si falla); **autorización** = qué puedes hacer (403).
- Las contraseñas se guardan como **hash Argon2** con sal: `hash::hash_password` / `hash::verify_password`.
- Un **JWT** es `cabecera.datos.firma`. Los datos (**claims**: `pid`, `exp`) **se pueden leer**; la **firma**, hecha con la clave secreta, impide **modificarlos**.
- Flujo: `register` → `login` (devuelve el token) → `Authorization: Bearer <token>` en cada petición.
- Proteger una ruta = pedir **`auth::JWT`** (solo el token) o **`auth::JWTWithUser<users::Model>`** (token + usuario) en el handler.
- Loco genera registro, verificación de email, login, recuperación de contraseña y magic link en `controllers/auth.rs`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Autenticación](../../glosario/44-auth-jwt/autenticacion.md) · [JWT](../../glosario/44-auth-jwt/jwt.md) · [Claims](../../glosario/44-auth-jwt/claims.md) · [Hash de contraseña](../../glosario/44-auth-jwt/hash-de-contrasena.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 43 · Validación de peticiones](43-validacion.md) · [Índice](../../README.md#hoja-de-ruta) · [45 · Seeds y fixtures →](45-seeds-fixtures.md)
<!-- /nav -->
