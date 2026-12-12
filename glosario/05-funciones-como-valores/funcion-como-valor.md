# Función como valor (puntero a función)

> Lección [05 · Funciones como valores](../../samples/05-funciones-como-valores/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

En Rust una función es un **valor**: se puede guardar en una variable, pasar a otra función, devolver o meter en una lista. Por eso se dice que las funciones son **"ciudadanos de primera clase"**.

La clave es la diferencia entre `doble` (la función misma, sin ejecutar) y `doble(4)` (llamarla: su resultado). Su tipo describe qué recibe y qué devuelve: `fn(i32) -> i32`.

Explicación completa: [lección 05](../../samples/05-funciones-como-valores/README.md).

## Ejemplos

```rust
fn doble(n: i32) -> i32 { n * 2 }

fn aplicar(operacion: fn(i32) -> i32, valor: i32) -> i32 {
    operacion(valor)
}

let f = doble;              // guardarla
println!("{}", f(4));       // 8
println!("{}", aplicar(doble, 5)); // pasarla: 10
```

## Para profundizar

- Cada función tiene un tipo único de tamaño cero (*fn item*, que el compilador muestra como `fn(i32) -> i32 {doble}`). Se convierte automáticamente al tipo **puntero a función** `fn(i32) -> i32` cuando hace falta, como al pasarla a un parámetro de ese tipo.
- Los **closures** que no usan variables de fuera también se convierten a `fn(...)`: `aplicar(|n| n + 100, 5)`. Los que sí las usan no; para aceptarlos se usan los traits `Fn`, `FnMut` y `FnOnce` ([lección 29](../29-closures/fn-fnmut-fnonce.md)).
- Es la base de patrones como *callbacks*, tablas de operaciones y los manejadores de rutas de axum y Loco (`get(listar)`).
