# Box

> Lección [27 · dyn, derive y traits estándar](../../samples/27-dyn-derive-traits-estandar/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`Box<T>` guarda un valor en el **heap** (la memoria grande y flexible, lección 16) y en su lugar deja solo un puntero, que siempre ocupa lo mismo. Cuando el `Box` sale de su bloque, el valor se libera solo.

Se usa en dos casos:

- **`Box<dyn Trait>`**: para mezclar tipos de tamaños distintos (un `Perro` y una `Vaca`) en una lista;
- **tipos recursivos**: un tipo que se contiene a sí mismo, como un nodo de una lista enlazada, que sin `Box` tendría tamaño infinito.

Fuera de esos casos casi nunca hace falta. Se ve a fondo en la [lección 35](../../samples/35-smart-pointers/README.md).

## Ejemplos

```rust
enum Lista {
    Nodo(i32, Box<Lista>), // sin Box: "recursive type has infinite size"
    Fin,
}

let l = Lista::Nodo(1, Box::new(Lista::Nodo(2, Box::new(Lista::Fin))));
```

## Para profundizar

`Box<T>` es el puntero propietario más simple: reserva un `T` en el heap y lo libera al hacer drop. Ocupa una palabra (dos si `T` no tiene tamaño conocido) y no tiene ningún otro coste en ejecución.

- **Tipos recursivos**: `enum Lista { Nodo(i32, Box<Lista>) }`. Sin la indirección, el tamaño del tipo sería infinito.
- **Tipos sin tamaño conocido**: `Box<dyn Trait>`, `Box<str>`, `Box<[T]>`.
- **Valores grandes**: mover un `Box` copia solo el puntero, no el contenido.
- **Semántica**: `Box<T>` se comporta como `T` gracias a `Deref`/`DerefMut`, y permite mover el contenido fuera con `*b`. No hay recolector de basura ni contadores: tiene exactamente un dueño.
