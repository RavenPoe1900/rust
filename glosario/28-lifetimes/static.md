# `'static`

> Lección [28 · Lifetimes (tiempos de vida)](../../samples/28-lifetimes/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`'static` es el lifetime de lo que **vive todo el programa**. Los textos escritos entre comillas en el código lo tienen, porque están guardados dentro del ejecutable:

```rust
let s: &'static str = "hola";
```

Cuidado: cuando hay un error de lifetimes, el compilador a veces sugiere `'static`, pero casi nunca es la solución. Algo creado mientras el programa corre (un `String`) no se puede volver `'static`; lo normal es devolver el valor propio.

En `T: 'static` (lo pide `thread::spawn`) significa otra cosa: "este tipo no contiene préstamos que puedan caducar". Un `String` lo cumple; un `&str` prestado de una variable local, no.

## Ejemplos

```rust
let s: &'static str = "hola";          // vive siempre
static VERSION: &str = "1.0.0";        // variable global, también 'static
```

## Para profundizar

`'static` es el lifetime que abarca toda la ejecución del programa. Tiene dos significados que conviene distinguir:

- **`&'static T`**: una referencia válida hasta el final del programa. Es el caso de los literales de texto (incrustados en el binario), los `static` y la memoria liberada a propósito (`Box::leak`).
- **`T: 'static`** (como bound): `T` **no contiene referencias con lifetime limitado**. Los tipos propios (`String`, `Vec<u8>`, `Arc<X>`) cumplen `'static` aunque se liberen en cualquier momento.

- **Dónde aparece**: `thread::spawn` y `tokio::spawn` exigen `F: 'static`, porque la tarea puede sobrevivir al ámbito que la crea. La solución habitual es mover datos propios (`move`) o compartir con `Arc`.
- **Error frecuente**: intentar "arreglar" errores de lifetime añadiendo `'static` a referencias, cuando lo que hace falta es pasar datos propios.
