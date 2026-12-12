# async / await

> Lección [37 · Async con Tokio](../../samples/37-async-tokio/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**`async`** y **`.await`** permiten escribir código que **espera** (la red, la base de datos, un archivo) **sin bloquear** el hilo: mientras una tarea espera, el hilo atiende otras.

```rust
async fn buscar_usuario(id: u32) -> String {
    sleep(Duration::from_millis(50)).await;   // espera sin bloquear
    format!("usuario#{id}")
}

let u = buscar_usuario(1).await;
```

- `async fn` es una función que puede pausarse.
- `.await` (detrás del valor, no delante como en JS) espera el resultado y cede el turno mientras tanto. Solo se puede usar dentro de algo `async`.

Es como un camarero que, mientras la cocina prepara un plato, atiende otras mesas.

## Ejemplos

```rust
async fn saludar() -> String {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    "hola".into()
}

let f = saludar();       // NO ha pasado nada todavía
let s = f.await;         // ahora sí se ejecuta
```

## Para profundizar

`async` transforma una función o un bloque en un constructor de un **Future**: al llamarla no se ejecuta nada y solo se crea una máquina de estados. `.await` cede el control al runtime hasta que el Future está listo, sin bloquear el hilo del sistema operativo.

- **Máquina de estados**: el compilador convierte cada `.await` en un punto de suspensión. Las variables vivas entre `.await` se guardan dentro del Future (de ahí su tamaño y el requisito `Send` si cruzan hilos).
- **Diferencia clave con JS**: una `Promise` se ejecuta al crearse; un Future de Rust es **perezoso** y no avanza hasta que alguien lo hace *poll* (`.await`, `spawn`, `join!`).
- **Bloqueo**: llamar a operaciones bloqueantes (`std::thread::sleep`, E/S síncrona, CPU intensiva) dentro de código async detiene el hilo del runtime y degrada todas las demás tareas. Para eso existe `spawn_blocking`.
- **Cancelación**: hacer drop de un Future lo cancela en su último punto de `.await`.
