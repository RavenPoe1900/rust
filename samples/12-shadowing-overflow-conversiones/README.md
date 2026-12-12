# 12 · Shadowing, overflow y conversiones

> Rust Book: capítulos 3.1 (shadowing) y 3.2 (overflow) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p shadowing-overflow-conversiones` · Tests: `cargo test -p shadowing-overflow-conversiones`

<!-- nav -->
[← 11 · Tuplas y arrays](../11-tuplas-arrays/README.md) · [Índice](../../README.md#hoja-de-ruta) · [13 · Condiciones e if →](../13-condiciones-if/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es el **shadowing** (volver a usar un nombre) y en qué se diferencia de `mut`;
- qué pasa cuando un número **no cabe** en su tipo (*overflow*) y cómo controlarlo;
- cómo **convertir** entre tipos de número de forma segura;
- cómo convertir **texto en número** con `parse`.

Conviene haber leído las lecciones [09](../09-variables/README.md) y [10](../10-tipos-basicos/README.md).

---

## Conceptos desde cero

### 1. Shadowing: volver a usar un nombre

**Shadowing** (en inglés, "hacer sombra") es crear una variable **nueva** con el **mismo nombre** que otra, usando `let` otra vez. La nueva "tapa" a la anterior, que ya no se puede usar por ese nombre.

```rust
let dato = "42";                    // texto
let dato: i32 = dato.parse().unwrap(); // número (nueva variable, mismo nombre)
let dato = dato * 2;                // otra más
println!("{dato}");
```

```text
84
```

Es útil para **transformar** un valor paso a paso sin inventar nombres como `dato_texto`, `dato_numero`, `dato_doble`.

**Diferencia con `mut`:**

| | `mut` | Shadowing |
|---|---|---|
| ¿Es la misma variable? | Sí, se modifica | No, se crea otra |
| ¿Puede cambiar de tipo? | **No** | **Sí** (texto → número) |
| Sintaxis | `x = nuevo_valor` | `let x = nuevo_valor` |

**Sombreado dentro de un bloque.** Si el segundo `let` está dentro de unas llaves `{ }`, la variable nueva solo tapa a la vieja **hasta la `}`**; después, la de fuera vuelve a verse con su valor original. Lo tienes con ejemplo en la [lección 03](../03-ambito/README.md) (regla 5).

### 2. Overflow: cuando un número no cabe

Un `u8` llega como máximo a 255. ¿Qué pasa si le sumas 1? Eso se llama **overflow** ("desbordamiento"): el resultado no cabe en el tipo.

Si los números están escritos directamente, el compilador lo detecta antes de ejecutar:

```rust
let n: u8 = 255;
let m = n + 1;
```

```text
error: this arithmetic operation will overflow
  |
3 |     let m = n + 1;
  |             ^^^^^ attempt to compute `u8::MAX + 1_u8`, which would overflow
```

Si el valor llega mientras el programa se ejecuta (por ejemplo, como argumento de una función), en modo debug (el de `cargo run`) el programa se detiene con un panic:

```rust
fn sumar_uno(n: u8) -> u8 {
    n + 1
}

fn main() {
    println!("{}", sumar_uno(255));
}
```

```text
thread 'main' panicked at src/main.rs:2:5:
attempt to add with overflow
```

En modo release, para ir más rápido, no comprueba y el número **da la vuelta**: 255 + 1 = 0. Como el comportamiento cambia según el modo, lo correcto es **decir explícitamente** qué quieres que pase, con estos métodos (un **método** es una función que se llama con un punto detrás de un valor: `n.wrapping_add(1)`; se explican a fondo en la [lección 18](../18-structs/README.md)):

```rust
let n: u8 = 255;
println!("{}", n.wrapping_add(1));     // da la vuelta
println!("{:?}", n.checked_add(1));    // avisa de que no cabe
println!("{:?}", 200u8.checked_add(1)); // sí cabe
println!("{}", n.saturating_add(1));   // se queda en el máximo
```

```text
0
None
Some(201)
255
```

| Método | Si no cabe | Cuándo usarlo |
|---|---|---|
| `checked_add` | Devuelve `None` ("no hay resultado"); si cabe, `Some(valor)` | Cuando el overflow es un error que quieres detectar |
| `saturating_add` | Se queda en el máximo (o mínimo) | Contadores, barras de progreso, volumen |
| `wrapping_add` | Da la vuelta | Cálculos donde dar la vuelta es lo correcto (hashes, relojes) |

`Some` y `None` forman el tipo `Option`, que sirve para "puede haber un valor o no". Lo verás en la [lección 19](../19-enums/README.md). Hay versiones para todas las operaciones: `checked_sub`, `checked_mul`...

### 3. Convertir entre tipos

Como Rust nunca convierte tipos por su cuenta, no puedes sumar un `i32` con un `i64`:

```rust
let a: i32 = 1;
let b: i64 = 2;
println!("{}", a + b);
```

```text
error[E0308]: mismatched types
  |
3 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

Hay tres formas de convertir:

**`as`**: rápida, pero **puede perder información sin avisar**.

```rust
println!("{}", 300i32 as u8);   // 44   (300 no cabe en u8: se pierde parte)
println!("{}", 3.99_f64 as i32); // 3    (se quitan los decimales, no redondea)
```

**`From`**: solo existe cuando la conversión **siempre** es segura (un `i32` siempre cabe en un `i64`).

```rust
let grande = i64::from(300i32);
println!("{grande}");  // 300
```

**`try_from`**: para conversiones que **pueden fallar**. Devuelve `Ok(valor)` si salió bien o `Err(...)` si no.

```rust
println!("{:?}", u8::try_from(200i32));  // cabe
println!("{:?}", u8::try_from(300i32));  // no cabe
```

```text
Ok(200)
Err(TryFromIntError(PosOverflow))
```

`Ok` y `Err` forman el tipo `Result`, que sirve para operaciones que pueden fallar; lo verás a fondo en la [lección 21](../21-errores/README.md).

**Regla práctica:** usa `From` cuando exista; `try_from` cuando pueda fallar; `as` solo cuando estés seguro de que el valor cabe.

#### Texto a número: `parse`

Para convertir un texto como `"42"` en un número se usa `.parse()`. Como un texto puede no ser un número (`"hola"`), devuelve `Ok` o `Err`:

```rust
println!("{:?}", "42".parse::<i32>());
println!("{:?}", "hola".parse::<i32>());
```

```text
Ok(42)
Err(ParseIntError { kind: InvalidDigit })
```

`parse` puede convertir a muchos tipos (`i32`, `u8`, `f64`...), así que **hay que decirle a cuál**. Hay dos formas:

```rust
let n: i32 = "42".parse().unwrap();     // anotando el tipo de la variable
let n = "42".parse::<i32>().unwrap();   // con ::<tipo> (se llama "turbofish")
```

`.unwrap()` saca el número del `Ok`. Si era un `Err`, hace panic. `.expect("mensaje")` hace lo mismo, pero con un mensaje propio. Úsalos solo cuando estés seguro de que el texto es un número; en la lección 21 verás cómo tratar el error correctamente.

Si no indicas el tipo, Rust no puede adivinarlo:

```rust
let n = "42".parse().unwrap();
```

```text
error[E0284]: type annotations needed
  |
1 |     let n = "42".parse().unwrap();
  |         ^        ----- type must be known at this point
help: consider giving `n` an explicit type
  |
1 |     let n: /* Type */ = "42".parse().unwrap();
```

---

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p shadowing-overflow-conversiones` y compara lo que sale con el código:

```text
── básico ──
espacios = 3
entrada + 1 = 43
── intermedio ──
wrapping:    0
checked:     None
saturating:  255
overflowing: (0, true)
── avanzado ──
as u8:    44
try_from: Err(TryFromIntError(PosOverflow))
from:     300
3.9 as i32 = 3
Ok(42) Err(ParseIntError { kind: InvalidDigit })
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Shadowing para cambiar el tipo de un dato, y `parse` |
| 🟡 Intermedio | `intermedio()` | `wrapping_`, `checked_`, `saturating_` y `overflowing_` |
| 🔴 Avanzado | `avanzado()` | `as`, `try_from` y `from`, y `parse::<i32>()` con éxito y con error |

`Some`, `None`, `Ok` y `Err` que ves en la salida son las formas de Rust de decir "hay valor / no hay valor" y "salió bien / salió mal". Se explican en las lecciones [19](../19-enums/README.md) y [21](../21-errores/README.md). `.expect("...")` y `.unwrap()` sacan el valor y detienen el programa si no lo hay.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| Panic `attempt to add with overflow` | El resultado no cabe en el tipo | `checked_add`, `saturating_add` o un tipo más grande |
| `mismatched types: expected i32, found i64` / `cannot add i64 to i32` | Operar con dos tipos de número distintos | Convertir uno con `From`, `try_from` o `as` |
| `type annotations needed` con `parse` | Rust no sabe a qué tipo convertir | `let n: i32 = ...` o `parse::<i32>()` |
| `mismatched types` al reasignar una variable `mut` | `mut` no permite cambiar el tipo | Usar shadowing: `let x = ...` |

## Cómo funciona Rust por dentro

**Sin conversiones automáticas.** Muchos errores en otros lenguajes vienen de conversiones que el lenguaje hace sin avisar (`"5" * "2"` en JavaScript da `10`, `"5" + "2"` da `"52"`). Rust obliga a convertir a mano para que siempre sepas qué pasa con tus datos.

**Overflow distinto en debug y release.** Comprobar cada suma tiene un pequeño coste. En debug se comprueba para encontrar errores mientras desarrollas; en release se omite para ganar velocidad. Por eso, cuando el overflow importa, se usan los métodos `checked_`, `saturating_` o `wrapping_`, que funcionan igual en los dos modos.

**Shadowing no cuesta nada.** Cada `let` crea una variable nueva, pero el compilador reutiliza la memoria cuando la anterior ya no se usa. No es más lento que `mut`.

## Resumen

- **Shadowing**: un nuevo `let` con el mismo nombre crea otra variable, que puede tener otro tipo.
- **Overflow**: usa `checked_`, `saturating_` o `wrapping_` para decidir qué pasa si un número no cabe.
- Convierte con `from` (siempre seguro), `try_from` (puede fallar) o `as` (puede perder datos).
- Texto a número con `parse`, indicando el tipo con una anotación o con `::<tipo>`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Overflow](../../glosario/12-shadowing-overflow-conversiones/overflow.md) · [Shadowing](../../glosario/12-shadowing-overflow-conversiones/shadowing.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 11 · Tuplas y arrays](../11-tuplas-arrays/README.md) · [Índice](../../README.md#hoja-de-ruta) · [13 · Condiciones e if →](../13-condiciones-if/README.md)
<!-- /nav -->
