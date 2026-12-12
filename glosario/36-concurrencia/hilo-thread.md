# Hilo (thread)

> Lección [36 · Concurrencia: hilos, canales y Mutex](../../samples/36-concurrencia/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **hilo** (*thread*) es una **línea de ejecución independiente** dentro de un programa. Con varios hilos, el programa puede hacer varias cosas a la vez, y repartir el trabajo entre los núcleos de la CPU.

```rust
let h = std::thread::spawn(|| {
    println!("hola desde otro hilo");
});
h.join().unwrap();   // esperar a que termine
```

Es como tener varios cocineros en una cocina: se termina antes, pero hay que organizarse para no usar el mismo cuchillo a la vez. El orden en que se ejecutan los hilos **no está garantizado**. Cuando `main` termina, el programa acaba aunque queden hilos sin terminar.

## Ejemplos

```rust
use std::thread;

let h = thread::spawn(|| {
    for i in 1..=3 { println!("hilo: {i}"); }
});
println!("main sigue trabajando");
h.join().unwrap();
```

## Para profundizar

Un hilo es una unidad de ejecución del sistema operativo con su propia pila, que comparte el espacio de memoria del proceso. `std::thread::spawn` crea un hilo nativo (modelo 1:1) a partir de una closure y devuelve un `JoinHandle<T>`.

- **Requisitos**: la closure debe ser `Send + 'static`, porque el hilo puede sobrevivir a la función que lo crea. Por eso se usa `move` y se comparten datos con `Arc`.
- **Hilos con ámbito**: `std::thread::scope` permite que los hilos tomen prestados datos locales (sin `'static`), ya que se garantiza que terminan antes de salir del ámbito.
- **Coste**: crear un hilo cuesta microsegundos y reserva una pila (2 MiB por defecto). Para miles de tareas concurrentes de E/S se usa async; para paralelismo de cómputo, *pools* como `rayon`.
- **Panics**: un panic en un hilo no tumba el proceso; se observa como `Err` en `join()`.
