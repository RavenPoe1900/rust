# `Fn` / `FnMut` / `FnOnce`

> Lección [29 · Closures](../../samples/29-closures/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Son los tres tipos de closure, según lo que hacen con las variables que capturan:

| Trait | Qué hace | Cuántas veces se puede llamar |
|---|---|---|
| `Fn` | solo **lee** | todas las que quieras |
| `FnMut` | **modifica** | todas, pero la variable de la closure debe ser `mut` |
| `FnOnce` | **se queda** con lo capturado | una sola vez |

Rust decide cuál es cada closure mirando su cuerpo. Tú los usas al **recibir** una closure: `fn aplicar(f: impl Fn(i32) -> i32)`. Pide `Fn` si puedes; `FnMut` si la closure necesita cambiar cosas, y `FnOnce` si solo la vas a llamar una vez.

## Ejemplos

```rust
fn aplicar<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
fn repetir<F: FnMut()>(mut f: F) { f(); f(); }
fn una_vez<F: FnOnce() -> String>(f: F) -> String { f() }

aplicar(|x| x + 1, 5);              // 6
let s = String::from("hola");
una_vez(move || s);                 // FnOnce: entrega s, no se puede repetir
```

## Para profundizar

Son los tres traits que describen cómo puede invocarse una closure (o una función), según lo que haga con su estado capturado:

- **`FnOnce`**: se puede llamar al menos una vez; puede consumir (mover fuera) lo capturado. Todas las closures lo implementan.
- **`FnMut`**: se puede llamar varias veces y modifica el estado capturado. Requiere `&mut` sobre la closure.
- **`Fn`**: se puede llamar varias veces, incluso concurrentemente, con acceso de solo lectura (`&`).

- **Jerarquía**: `Fn ⊂ FnMut ⊂ FnOnce`. Toda `Fn` sirve donde se pide `FnMut` o `FnOnce`.
- **Diseño de APIs**: pedir el bound **más permisivo para quien llama**: `FnOnce` si se invoca una vez (`Option::map`, `thread::spawn`), `FnMut` si se invoca varias veces de forma secuencial (`Iterator::for_each`) y `Fn` si se comparte o se invoca concurrentemente.
- **Punteros a función**: `fn(i32) -> i32` implementa los tres.
