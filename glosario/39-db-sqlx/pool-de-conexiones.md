# Pool de conexiones

> Lección [39 · Base de datos con sqlx](../../samples/39-db-sqlx/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **pool de conexiones** es un **grupo de conexiones a la base de datos ya abiertas**, que se prestan a quien las necesita y se devuelven al terminar. Abrir una conexión es lento, así que no se abre una por consulta.

Como los carritos de un supermercado: coges uno de la entrada, lo usas y lo devuelves.

```rust
let pool = SqlitePoolOptions::new().max_connections(5).connect("sqlite://datos.db").await?;
sqlx::query("...").execute(&pool).await?;   // toma una conexión, la usa y la devuelve
```

Es barato de clonar, así que se comparte entre todos los handlers de la API como estado. Loco lo crea por ti.

## Ejemplos

```rust
let pool = sqlx::sqlite::SqlitePoolOptions::new()
    .max_connections(5)
    .connect("sqlite://gatos.db").await?;
// se guarda en el estado compartido y todos los handlers lo usan
```

## Para profundizar

Un pool de conexiones mantiene un conjunto de conexiones abiertas y autenticadas que se **prestan** a cada operación y se devuelven al terminar. Evita el coste de abrir una conexión por petición (TCP, TLS, autenticación: varios milisegundos) y limita la carga sobre la base de datos.

- **Parámetros**: `max_connections` (límite superior, que hay que ajustar al límite del servidor), `min_connections`, `acquire_timeout` (cuánto esperar por una conexión libre), `idle_timeout` y `max_lifetime`.
- **Contención**: si todas las conexiones están ocupadas, las peticiones esperan; una transacción larga o una conexión retenida durante una llamada lenta degrada todo el servicio.
- **En sqlx**: `Pool<DB>` es un `Arc` interno; clonarlo es barato y se comparte como estado de la aplicación. Las conexiones se devuelven automáticamente al hacer drop.
