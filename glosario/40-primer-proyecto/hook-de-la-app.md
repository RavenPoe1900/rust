# Hook de la app

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Los **hooks** de la aplicación son los métodos del trait `Hooks` que implementas en `src/app.rs`. Son **puntos donde Loco te pregunta algo o te deja actuar** durante el arranque:

| Hook | Para qué |
|---|---|
| `routes` | registrar los controllers |
| `after_context` | cambiar el `AppContext` antes de arrancar |
| `connect_workers` | registrar los trabajos en segundo plano |
| `register_tasks` | registrar las tareas de terminal |
| `seed` | cargar datos iniciales |

Loco los llama en el momento adecuado; tú solo rellenas lo que te interesa. Lo que no está registrado en un hook (un controller, un worker) no existe para la aplicación.

## Ejemplos

```rust
// src/app.rs
impl Hooks for App {
    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::productos::routes())
    }
    // también: connect_workers, register_tasks, seed, truncate...
}
```

## Para profundizar

Los *hooks* son los métodos del trait `Hooks`, que implementa el struct `App` de `src/app.rs`. Loco los invoca en momentos concretos del ciclo de vida, y son el punto central de configuración de la aplicación (el equivalente al `AppModule` y `main.ts` de NestJS).

- **Registro**: `routes` (controllers), `connect_workers` (workers en la cola), `register_tasks` (tasks de CLI) e `initializers` (componentes con arranque propio, como el broadcaster o OpenAPI).
- **Datos**: `seed` (carga de fixtures) y `truncate` (vaciado de tablas en tests y en `seed --reset`).
- **Ciclo de vida**: `boot` (crea el contexto y arranca), `after_context` (permite modificar el `AppContext`, por ejemplo para añadir el cache) y `after_routes` (añadir capas de axum al router final).
- **Orden**: se configura el contexto, después se inicializan los componentes y por último se montan las rutas y se arranca el servidor.
