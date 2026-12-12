# Vec

> Lección [20 · Colecciones: Vec, String, HashMap](../../samples/20-colecciones/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **`Vec`** es una **lista de valores del mismo tipo que puede crecer y decrecer**. Es el equivalente al `Array` de JavaScript y la colección más usada en Rust.

```rust
let mut notas = vec![7, 9];
notas.push(10);          // añadir
let n = notas[0];        // leer (panic si no existe)
let m = notas.get(5);    // leer de forma segura: None si no existe
```

Su tipo es `Vec<T>`, donde `T` es el tipo de los elementos: `Vec<i32>`, `Vec<String>`. Guarda los elementos en el heap.

## Ejemplos

```rust
let mut v = vec![1, 2];
v.push(3);
println!("{}", v[0]);          // 1
println!("{:?}", v.get(10));   // None, sin panic
for n in &v { println!("{n}"); }
```

## Para profundizar

`Vec<T>` es un array dinámico que crece en el heap. Se representa con tres palabras (puntero, longitud y capacidad) y almacena los elementos de forma contigua.

- **Crecimiento**: cuando `len == capacity`, reserva un buffer mayor (aproximadamente el doble) y mueve los elementos, por lo que `push` tiene coste O(1) amortizado. Con `with_capacity(n)` o `reserve(n)` se evitan reubicaciones.
- **Invalidación**: una reubicación cambia la dirección de los elementos. Por eso el borrow checker prohíbe mantener referencias a elementos mientras se hace `push`.
- **Complejidad**: indexar y `push`/`pop` al final cuestan O(1); `insert`/`remove` en medio, O(n). `swap_remove` elimina en O(1) si el orden no importa. Para una cola de doble extremo se usa `VecDeque`.
- **Slice**: `Vec<T>` se convierte en `&[T]` por *deref*, así que hereda toda la API de los slices.
