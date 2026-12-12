# API key

> Lección [56 · Autenticación con API key](../../loco/lecciones/56-api-key.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **API key** (clave de API) es un **texto largo, aleatorio y secreto** que identifica a quien llama a una API, pensado para **programas** (scripts, integraciones) más que para personas: no hay login y no caduca hasta que se cambia. Se envía en cada petición (`Authorization: Bearer lo-...`) y el servidor la busca en la base de datos. En Loco se exige con el extractor `auth::ApiToken<users::Model>`.

## Ejemplos

```http
GET /api/productos HTTP/1.1
Authorization: Bearer lo-4f9c2a7e1b...
```

```rust
// en Loco, el extractor busca al usuario por su api_key; si no existe → 401
async fn exportar(auth: auth::ApiToken<users::Model>) -> Result<Response> {
    format::json(format!("hola, {}", auth.user.name))
}
```

## Para profundizar

Una API key es una credencial secreta, opaca y de larga duración que identifica a un cliente programático (servicio, script o integración) en lugar de a una persona interactiva. Se envía en cada petición, normalmente en una cabecera (`Authorization: Bearer ...` o `X-API-Key`).

- **Frente a un JWT**: la key no contiene información, así que el servidor la busca en su almacenamiento en cada petición. Eso permite **revocarla al instante**, a costa de una consulta (cacheable).
- **Almacenamiento**: lo ideal es guardar solo un **hash** de la key (SHA-256 es suficiente porque la key es aleatoria y de alta entropía), mostrarla una única vez al crearla y usar un prefijo identificable (`lo-...`) que facilite detectarla si se filtra.
- **Gestión**: rotación, alcance limitado (*scopes*), fecha de expiración, registro del último uso y limitación de tasa por key.
- **En Loco**: el extractor `auth::ApiToken<users::Model>` valida la key y carga el usuario asociado.
