# Estado compartido

> Lección [38 · API REST con Axum](../../samples/38-api-axum/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **estado compartido** son los datos que **todas las peticiones** necesitan: la conexión a la base de datos, la configuración, una caché...

Como cada petición se atiende en su propia tarea, y pueden ir en hilos distintos, el estado se envuelve en `Arc` (varios dueños) y, si se modifica, en un `Mutex` o `RwLock`:

```rust
type AppState = Arc<RwLock<Db>>;

Router::new().route("/gatos", get(listar)).with_state(AppState::default());

async fn listar(State(db): State<AppState>) -> ... { let db = db.read().unwrap(); ... }
```

Cada handler lo pide con el extractor `State`. Es el equivalente a inyectar un *Service* en NestJS. En Loco se llama `AppContext`.

## Ejemplos

```rust
#[derive(Clone)]
struct AppState { db: sqlx::SqlitePool }

async fn listar(State(st): State<AppState>) -> Json<Vec<Gato>> { /* usa st.db */ }

let app = Router::new()
    .route("/gatos", get(listar))
    .with_state(AppState { db: pool });
```

## Para profundizar

El estado compartido son los recursos de vida larga que todos los handlers necesitan (pool de base de datos, configuración, clientes HTTP, cachés). En axum se registra con `Router::with_state(estado)` y se obtiene con el extractor `State<S>`.

- **Requisitos**: `S: Clone + Send + Sync + 'static`. axum clona el estado en cada petición, así que debe ser barato de clonar: se envuelven los recursos en `Arc` o se usan tipos que ya lo son internamente (`PgPool`).
- **Tipado estático**: el tipo de estado forma parte del tipo del `Router`, y un handler que pide un `State` incorrecto no compila. `FromRef` permite extraer subestados (`State<PgPool>` desde `AppState`).
- **Mutabilidad**: el estado es compartido, así que cualquier dato mutable debe ir protegido (`Mutex`, `RwLock`, tipos atómicos) o delegarse en un almacenamiento externo (BD, Redis).
- **Frente a `Extension`**: `State` se comprueba al compilar; `Extension` falla en ejecución si falta.
