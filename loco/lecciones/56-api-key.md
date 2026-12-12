# 56 · Autenticación con API key

> Código de la lección: `integracion` en [tienda/src/controllers/perfil.rs](../tienda/src/controllers/perfil.rs) · `before_save` y `impl Authenticable` en [tienda/src/models/users.rs](../tienda/src/models/users.rs)
> Probar (con el servidor arrancado):
> `curl localhost:5150/api/perfil/integracion -H "Authorization: Bearer lo-95ec80d7-cb60-4b70-9b4b-9ef74cb88758"`
> (la `api_key` de `user1` en [src/fixtures/users.yaml](../tienda/src/fixtures/users.yaml))

<!-- nav -->
[← 55 · Actualizaciones en vivo: Turbo Streams sobre SSE](55-live-updates-sse.md) · [Índice](../../README.md#hoja-de-ruta) · [57 · OAuth2: iniciar sesión con GitHub o Google →](57-oauth2.md)
<!-- /nav -->

## Qué vas a aprender

- qué es una **API key** y en qué se diferencia de un JWT;
- cuándo usar cada una: **personas** frente a **programas**;
- cómo se protege una ruta con **`auth::ApiToken<users::Model>`**;
- de dónde sale la clave de cada usuario (`users.api_key`, generada al crearlo);
- el trait **`Authenticable`**, que conecta los extractores de Loco con tu modelo de usuario;
- cómo guardar, enviar y **rotar** claves de forma segura.

Usa lo visto en la lección [44](44-auth-jwt.md) (autenticación, JWT, extractores de autenticación).

---

## Conceptos desde cero

### 1. ¿Qué es una API key?

En la lección 44, una **persona** inicia sesión con email y contraseña y recibe un JWT que caduca en 7 días. Pero a veces quien llama a la API **no es una persona**: un script que cada noche descarga los pedidos, otro sistema de la empresa, una integración con un servicio externo. Un programa no puede "iniciar sesión" escribiendo una contraseña ni renovar un token cada semana a mano.

Una **API key** (clave de API) es un **texto largo y secreto** que identifica a quien llama, **sin login y sin caducidad**. Se genera una vez, se copia en la configuración del programa y este la envía en cada petición.

**Analogía:** un JWT es la pulsera de un festival (te la ponen al entrar y vale unos días). Una API key es la llave de la oficina que le das a la empresa de limpieza: siempre la misma, abre hasta que cambies la cerradura.

| | JWT (lección 44) | API key |
|---|---|---|
| Para | **personas** (login con contraseña) | **programas** (scripts, integraciones) |
| Se obtiene | al iniciar sesión | se genera una vez y se copia |
| Caduca | sí (`exp`, 7 días aquí) | no, hasta que se **cambia** (rota) |
| Lleva datos dentro | sí (claims) | no: es un texto aleatorio |
| Para comprobarla | se verifica la firma (sin base de datos) | se busca en la base de datos |
| Si se filtra | sirve hasta que caduque | sirve **hasta que la cambies** |

### 2. Proteger una ruta: `auth::ApiToken`

Igual que en la lección 44, la protección es **pedir un extractor** en el handler. [`perfil.rs`](../tienda/src/controllers/perfil.rs):

```rust
#[debug_handler(state = AppContext)]
async fn integracion(auth: auth::ApiToken<users::Model>) -> Result<Response> {
    format::json(json!({ "integracion_de": auth.user.email }))
}
```

`auth::ApiToken<users::Model>` lee la cabecera `Authorization: Bearer <clave>`, **busca un usuario con esa `api_key`** y, si lo encuentra, lo deja en `auth.user`. Si no, responde 401 y el handler no se ejecuta.

Pruebas reales:

```text
$ curl localhost:5150/api/perfil/integracion -H "Authorization: Bearer lo-95ec80d7-cb60-4b70-9b4b-9ef74cb88758"
{"integracion_de":"user1@example.com"}   [200]

$ curl localhost:5150/api/perfil/integracion -H "Authorization: Bearer lo-clave-falsa"
{"error":"unauthorized","description":"You do not have permission to access this resource"}   [401]

$ curl localhost:5150/api/perfil/integracion
{"error":"unauthorized", ...}   [401]
```

**Cada extractor acepta solo su tipo de credencial**, aunque las dos vayan en la misma cabecera:

```text
# un JWT válido en la ruta de API key
$ curl localhost:5150/api/perfil/integracion -H "Authorization: Bearer $TOKEN_JWT"
{"error":"unauthorized", ...}   [401]

# una API key válida en la ruta de JWT
$ curl localhost:5150/api/perfil/claims -H "Authorization: Bearer lo-95ec80d7-..."
{"error":"unauthorized", ...}   [401]
```

### 3. De dónde sale la clave

Cada usuario tiene una columna `api_key`. Se rellena **sola al crear el usuario**, en el hook `before_save` del modelo ([`models/users.rs`](../tienda/src/models/users.rs), el mismo tipo de hook que vimos en la lección 41):

```rust
async fn before_save<C>(self, _db: &C, insert: bool) -> Result<Self, DbErr> {
    self.validate()?;
    if insert {                                    // solo al crear, no al modificar
        let mut this = self;
        this.pid = ActiveValue::Set(Uuid::new_v4());
        this.api_key = ActiveValue::Set(format!("lo-{}", Uuid::new_v4()));
        Ok(this)
    } else {
        Ok(self)
    }
}
```

- **`Uuid::new_v4()`** genera un identificador **aleatorio** de 128 bits (por ejemplo `95ec80d7-cb60-4b70-9b4b-9ef74cb88758`). Es imposible de adivinar en la práctica.
- El prefijo **`lo-`** sirve para reconocer de un vistazo qué es (y para que herramientas que buscan secretos filtrados en código lo detecten).

Las claves reales en la base de datos de desarrollo:

```text
user1@example.com     | lo-95ec80d7-cb60-4b70-9b4b-9ef74cb88758
user2@example.com     | lo-153561ca-fa84-4e1b-813a-c62526d0a77e
leccion26@example.com | lo-2f1958fd-396b-4b13-8e1b-014fa5c3dac3
```

### 4. `Authenticable`: cómo encuentra Loco al usuario

Los extractores de Loco (`JWTWithUser`, `ApiToken`) no saben cómo es **tu** tabla de usuarios. Se lo dices implementando el trait **`Authenticable`** en tu modelo:

```rust
#[async_trait]
impl Authenticable for Model {
    // usada por auth::ApiToken<users::Model>
    async fn find_by_api_key(db: &DatabaseConnection, api_key: &str) -> ModelResult<Self> {
        Self::find_by_api_key(db, api_key).await
    }

    // usada por auth::JWTWithUser<users::Model>, con el `pid` del token
    async fn find_by_claims_key(db: &DatabaseConnection, claims_key: &str) -> ModelResult<Self> {
        Self::find_by_pid(db, claims_key).await
    }
}
```

Y la búsqueda es una consulta normal de SeaORM:

```rust
pub async fn find_by_api_key(db: &DatabaseConnection, api_key: &str) -> ModelResult<Self> {
    let user = users::Entity::find()
        .filter(model::query::condition().eq(users::Column::ApiKey, api_key).build())
        .one(db)
        .await?;
    user.ok_or_else(|| ModelError::EntityNotFound)
}
```

Si no la encuentra, devuelve un error y el extractor lo convierte en **401**. Es un ejemplo de trait (lección 25) usado para que una librería (Loco) trabaje con tus tipos.

### 5. Buenas prácticas con API keys

- **Siempre por HTTPS.** La clave viaja en cada petición; sin cifrar, cualquiera en la red podría copiarla.
- **En una cabecera, nunca en la URL.** Las URLs se guardan en logs, historiales y proxies (`?api_key=...` acabaría escrito en muchos sitios).
- **Nunca en el código ni en el repositorio**: en variables de entorno o en un gestor de secretos.
- **Rotar**: poder generar una clave nueva e invalidar la vieja si se filtra. En este proyecto no hay una ruta para eso; se podría hacer con una task (lección 49) que haga `api_key = Set(format!("lo-{}", Uuid::new_v4()))`.
- **Guardarlas como hash.** Aquí la `api_key` se guarda **tal cual** en la base de datos: si alguien roba la base de datos, puede usar todas las claves. Lo más seguro es guardar solo un hash (como las contraseñas, lección 44) y enseñar la clave **una sola vez**, al crearla. Para una clave aleatoria larga basta un hash rápido (SHA-256), no hace falta Argon2.
- **Una clave por integración**, si es posible, y con los permisos mínimos: así puedes revocar solo la que se filtró.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Llamar a `/api/perfil/integracion` con la clave de `user1` y con una falsa | `auth::ApiToken` (sección 2) |
| 🟡 Intermedio | Mirar `before_save` en [users.rs](../tienda/src/models/users.rs) y la columna `api_key` en [users.yaml](../tienda/src/fixtures/users.yaml) | De dónde sale la clave (sección 3) |
| 🔴 Avanzado | Leer `impl Authenticable` y el test `l38_api_key` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs); escribir una task que rote la clave de un usuario | `Authenticable` y rotación (secciones 4 y 5) |

**Del código, lo que no se ha explicado arriba:**
- `self.validate()?` en `before_save` valida el modelo de usuario (email con formato correcto, etc.) antes de guardarlo, con las reglas de la lección 43.
- `model::query::condition().eq(...).build()` es una forma de Loco de construir el filtro; equivale a `.filter(users::Column::ApiKey.eq(api_key))`.
- El test registra un usuario con `init_user_login`, usa **su** `api_key` (`usuario.user.api_key`) y comprueba que una clave falsa da 401.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `passport-headerapikey` + `AuthGuard('api-key')` | extractor `auth::ApiToken<users::Model>` |
| `validate(apiKey)` en la estrategia | `Authenticable::find_by_api_key` en el modelo |
| `@UseGuards(...)` en el controller | pedir el extractor en el handler |
| cabecera `x-api-key` (habitual) | `Authorization: Bearer <clave>` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `401` con una clave correcta | Falta `Bearer ` delante | `Authorization: Bearer lo-...` |
| `401` usando un JWT | La ruta pide `ApiToken`, no `JWT` | Enviar la API key, o cambiar el extractor |
| `the trait Authenticable is not implemented` | El modelo no implementa el trait | `impl Authenticable for Model` |
| La clave aparece en logs | Se envió en la URL | Enviarla en una cabecera |
| Una clave filtrada sigue funcionando | Las API keys no caducan | Rotarla (generar otra) |
| Robo de la base de datos = robo de todas las claves | Se guardan en claro | Guardar un hash |

## Cómo funciona por dentro

**El extractor busca en la base de datos.** `auth::ApiToken<T>` saca el texto de después de `Bearer `, llama a `T::find_by_api_key(&ctx.db, clave)` y, si hay usuario, construye `ApiToken { user }`. Es **una consulta por petición**: más lento que validar un JWT, pero permite revocar una clave al instante (basta con cambiarla en la base de datos).

**El tipo dice qué credencial acepta.** `auth::JWT`, `auth::JWTWithUser<T>` y `auth::ApiToken<T>` son tipos distintos con su propia lógica de extracción. Por eso un JWT no vale donde se pide `ApiToken` aunque los dos vayan en `Authorization: Bearer`: cada extractor interpreta el texto a su manera.

**Genérico sobre el modelo.** `ApiToken<T>` funciona con cualquier `T: Authenticable`. Loco no conoce tu tabla `users`; tú le das la forma de buscar, y él se encarga del resto (leer la cabecera, responder 401).

## Resumen

- Una **API key** es una clave secreta y aleatoria para **programas**: sin login, sin caducidad. Un **JWT** es para **personas** y caduca.
- Proteger una ruta: pedir **`auth::ApiToken<users::Model>`** en el handler; `auth.user` es el dueño de la clave.
- Cada usuario tiene una `api_key` (`lo-<uuid>`) generada en **`before_save`** al crearlo.
- El trait **`Authenticable`** (`find_by_api_key`, `find_by_claims_key`) le dice a Loco cómo encontrar al usuario.
- Buenas prácticas: HTTPS, en cabecera (nunca en la URL), fuera del código, **rotables** y, mejor, guardadas como **hash**.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[API key](../../glosario/56-api-key/api-key.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 55 · Actualizaciones en vivo: Turbo Streams sobre SSE](55-live-updates-sse.md) · [Índice](../../README.md#hoja-de-ruta) · [57 · OAuth2: iniciar sesión con GitHub o Google →](57-oauth2.md)
<!-- /nav -->
