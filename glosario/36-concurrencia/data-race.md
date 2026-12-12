# Data race

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **condición de carrera** (*data race*) ocurre cuando **dos hilos acceden al mismo dato a la vez y al menos uno lo modifica**. El resultado depende de quién llegue antes y puede ser incorrecto: por ejemplo, dos hilos suman 1 a un contador y solo se guarda una de las sumas.

En otros lenguajes es de los bugs más difíciles de encontrar, porque solo falla de vez en cuando.

**En Rust no compila**: la regla de "un solo `&mut` a la vez" (lección 17) lo impide, junto con los traits `Send` y `Sync`. Para compartir datos entre hilos hay que usar `Mutex`, atómicos o canales.

## Ejemplos

```rust
let mut total = 0;
std::thread::spawn(|| total += 1);
// ERROR: closure may outlive the current function, but it borrows `total`
// solución: Arc<Mutex<i32>> o un tipo atómico (AtomicU32)
```

## Para profundizar

Una *data race* ocurre cuando dos o más hilos acceden a la misma posición de memoria de forma concurrente, al menos uno escribe y no existe sincronización que ordene los accesos. En C/C++ es comportamiento indefinido.

- **Prevención en Rust**: las reglas de préstamo (un único `&mut` o varios `&`) junto con `Send`/`Sync` hacen que una *data race* sea **imposible en código seguro**: el programa no compila.
- **Lo que Rust no previene**: las *race conditions* lógicas (resultados que dependen del orden de ejecución, como un *check-then-act* entre dos `lock()`), los *deadlocks* y la inanición (*starvation*). Estos se evitan con diseño: transacciones, un único candado para operaciones compuestas o paso de mensajes.
- **Herramientas**: `loom` (exploración de entrelazados en tests) y ThreadSanitizer (`-Zsanitizer=thread` en nightly).
