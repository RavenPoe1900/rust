# Tarea (task)

> Lección [37 · Async con Tokio](../../samples/37-async-tokio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **tarea** (*task*) es un Future que el runtime ejecuta **por su cuenta**, en segundo plano. Se lanza con `tokio::spawn`:

```rust
let h = tokio::spawn(async {
    // trabajo en segundo plano
    42
});
let r = h.await.unwrap();   // esperar su resultado
```

Es la versión async de un hilo, pero muchísimo más ligera: puedes tener cientos de miles. Puede ejecutarse en cualquier hilo del runtime, así que lo que se lleva debe ser `Send` y normalmente hace falta `async move`.

En Axum, cada petición HTTP que llega se atiende en su propia tarea.

## Ejemplos

```rust
let tareas: Vec<_> = (1..=3).map(|id| {
    tokio::spawn(async move {
        sleep(Duration::from_millis(100)).await;
        id * 10
    })
}).collect();

for t in tareas { println!("{}", t.await.unwrap()); } // 10, 20, 30
```

## Para profundizar

Una tarea es un Future de nivel superior que el runtime planifica de forma independiente, creada con `tokio::spawn(future)`. Es el equivalente async de un hilo (*green thread*), pero ocupa del orden de cientos de bytes, por lo que se pueden tener cientos de miles.

- **Requisitos**: el Future debe ser `Send + 'static` (puede ejecutarse en cualquier hilo del runtime y sobrevivir al llamador).
- **Resultado**: `spawn` devuelve un `JoinHandle<T>`. Hacer drop del handle **no** cancela la tarea (queda desacoplada); para cancelarla se usa `handle.abort()`.
- **Planificación cooperativa**: una tarea solo cede el control en un `.await`. Un bucle de CPU sin `.await` bloquea al hilo que la ejecuta; para eso están `spawn_blocking` y `yield_now`.
- **Gestión de grupos**: `JoinSet` recoge resultados a medida que terminan y cancela las tareas pendientes al hacer drop; `CancellationToken` (tokio-util) permite un apagado ordenado.
