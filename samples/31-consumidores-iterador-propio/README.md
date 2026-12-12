# 31 · Consumidores, más adaptadores e iterador propio

> Rust Book: capítulos 13.2 y 13.3 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p consumidores-iteradores` · Tests: `cargo test -p consumidores-iteradores`

<!-- nav -->
[← 30 · Iteradores: qué son, map, filter y pereza](../30-iteradores/README.md) · [Índice](../../README.md#hoja-de-ruta) · [32 · Testing →](../32-testing/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- los **consumidores** (`collect`, `sum`, `count`, `find`, `min`, `max`...);
- más adaptadores útiles: `zip`, `fold`, `flat_map`, `windows`, `partition`, `any`, `all`...;
- cómo crear **tu propio iterador** implementando `next`;
- cómo usar iteradores infinitos con `take` y `take_while`.

Conviene haber leído la [lección 30](../30-iteradores/README.md) (iteradores, `map` y `filter`).

---

## Conceptos desde cero

### 1. Consumidores: `collect`, `sum`, `count`...

Los **consumidores** recorren el iterador hasta el final y producen un resultado. Son los que ponen en marcha la cadena:

```rust
let numeros = vec![1, 2, 3, 4, 5, 6];
let total: i32 = numeros.iter().sum();
let cuantos = numeros.iter().filter(|n| **n > 3).count();
let maximo = numeros.iter().max();
let primero_grande = numeros.iter().find(|n| **n > 3);
println!("{total} {cuantos} {:?} {:?}", maximo, primero_grande);
```

```text
21 3 Some(6) Some(4)
```

| Consumidor | Devuelve |
|---|---|
| `collect()` | una colección (`Vec`, `String`, `HashMap`...) con todos los elementos |
| `sum()` / `product()` | la suma / el producto |
| `count()` | cuántos hay |
| `max()` / `min()` | el mayor / el menor, en un `Option` (la lista podría estar vacía) |
| `find(condición)` | el primero que la cumple, en un `Option` |
| `any(condición)` / `all(condición)` | `true` si alguno / todos la cumplen |
| `position(condición)` | la posición del primero que la cumple, en un `Option` |
| `fold(inicial, closure)` | un valor acumulado (como `reduce` de JS) |
| `for x in ...` | el bucle también consume |

**`collect` necesita saber qué construir.** Puede crear un `Vec`, un `String`, un `HashMap`... así que hay que decírselo:

```rust
let dobles = numeros.iter().map(|n| n * 2).collect();   // ❌ ¿collect en qué?
```

```text
error[E0283]: type annotations needed
 --> src/main.rs:3:9
  |
3 |     let dobles = numeros.iter().map(|n| n * 2).collect();
  |         ^^^^^^                                 ------- type must be known at this point
  |
help: consider giving `dobles` an explicit type
  |
3 |     let dobles: Vec<_> = numeros.iter().map(|n| n * 2).collect();
  |               ++++++++
```

Se arregla de dos formas: con el tipo en la variable (`let dobles: Vec<i32> = ...`) o con el *turbofish* en el método (`.collect::<Vec<i32>>()`). `Vec<_>` significa "un `Vec`, y el tipo de dentro dedúcelo tú".

### 2. Más adaptadores útiles

```rust
let nombres = ["ana", "luis", "eva"];
let edades = [30, 25, 35];

for (i, n) in nombres.iter().enumerate() {         // con su posición
    println!("{i}: {n}");
}

for (n, e) in nombres.iter().zip(edades.iter()) {  // dos listas a la vez
    println!("{n} tiene {e}");
}

let r: Vec<i32> = (1..=10).skip(2).take(3).collect();   // salta 2, toma 3
println!("{:?}", r);

let al_reves: Vec<i32> = (1..=5).rev().collect();       // al revés
println!("{:?}", al_reves);

println!("{} {}", edades.iter().any(|e| *e > 33), edades.iter().all(|e| *e > 18));
println!("{:?}", nombres.iter().position(|n| *n == "eva"));

let suma = edades.iter().fold(0, |acumulado, e| acumulado + e);
println!("{suma}");

let unido = nombres.iter().map(|n| n.to_uppercase()).collect::<Vec<_>>().join(", ");
println!("{unido}");
```

```text
0: ana
1: luis
2: eva
ana tiene 30
luis tiene 25
eva tiene 35
[3, 4, 5]
[5, 4, 3, 2, 1]
true true
Some(2)
90
ANA, LUIS, EVA
```

| Adaptador | Qué hace | JS |
|---|---|---|
| `map(f)` | transforma cada elemento | `.map()` |
| `filter(f)` | deja pasar los que cumplen `f` | `.filter()` |
| `enumerate()` | añade la posición: `(0, a), (1, b)...` | `.forEach((x, i) => ...)` |
| `zip(otro)` | empareja con otro iterador | — |
| `take(n)` / `skip(n)` | los `n` primeros / salta los `n` primeros | `.slice()` |
| `rev()` | al revés | `.reverse()` |
| `chain(otro)` | uno detrás de otro | `.concat()` |
| `flat_map(f)` | `map` que devuelve varios y los aplana | `.flatMap()` |

`fold(0, |acumulado, e| acumulado + e)` empieza con `0` y, para cada elemento, calcula el nuevo acumulado: 0+30 = 30, 30+25 = 55, 55+35 = 90.

### 3. Tu propio iterador

Para crear un iterador basta con implementar el trait `Iterator`: decir qué tipo de elemento da (`type Item`) y escribir `next`:

```rust
struct CuentaAtras {
    n: u32,
}

impl Iterator for CuentaAtras {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            None                  // se acabó
        } else {
            self.n -= 1;
            Some(self.n + 1)
        }
    }
}

fn main() {
    for x in (CuentaAtras { n: 3 }) {
        println!("{x}...");
    }
    println!("¡despegue!");

    let pares: Vec<u32> = CuentaAtras { n: 10 }.filter(|n| n % 2 == 0).collect();
    println!("{:?}", pares);
}
```

```text
3...
2...
1...
¡despegue!
[10, 8, 6, 4, 2]
```

Escribiendo solo `next` recibes **gratis** todos los adaptadores y consumidores (`filter`, `map`, `collect`, `sum`...), porque son métodos por defecto del trait `Iterator` (lección 25, sección 2).

---

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p consumidores-iteradores` y compara lo que sale con el código:

```text
── básico ──
collect: [2, 4, 6]
sum: 21
count: 3
find: Some(4)
min: Some(1), max: Some(6)
── intermedio ──
zip: ["ana:30", "luis:25", "eva:35"]
fold: 90
flat_map: ["hola", "mundo", "adiós", "mundo"]
windows: [2, 3, 4]
partition: [2, 4, 6] [1, 3, 5]
any=true all=true position=Some(2) max_by_key=Some("luis")
── avanzado ──
fib: [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
suma de fib pares < 100: 44
elementos antes de que el siguiente desborde u64: 92
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | `collect`, `sum`, `count`, `find`, `min` y `max` |
| 🟡 Intermedio | `intermedio()` | `zip`, `fold`, `flat_map`, `windows`, `partition`, `any`, `all`, `position` y `max_by_key` |
| 🔴 Avanzado | `Fibonacci`, `avanzado()` | Un iterador propio e infinito, con `take`, `take_while` y `count` |

**Del código, lo que no se ha explicado arriba:**
- `.copied()` convierte cada `&i32` en `i32` (copia el número), para poder juntarlos en un `Vec<i32>`.
- `sum::<i32>()`: el *turbofish* dice de qué tipo es la suma, porque Rust no puede deducirlo.
- **`Fibonacci` es infinito**: `next` siempre devuelve `Some`... hasta que el número siguiente no cabe en un `u64`. `checked_add` devuelve `None` si la suma desborda, y el `?` hace que `next` devuelva `None` en ese caso. Por eso `.take(10)` es imprescindible: sin él, `collect` intentaría guardar todos.
- `windows(2)`: recorre la lista de dos en dos solapados: `[1,3]`, `[3,6]`, `[6,10]`.
- `max_by_key(|n| n.len())`: el mayor según una medida (aquí, la longitud del texto).

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0283: type annotations needed` en `collect` | `collect` no sabe qué construir | `let x: Vec<_> = ...` o `collect::<Vec<_>>()` |
| El programa no termina o se queda sin memoria | `collect` o `sum` sobre un iterador infinito | Limitarlo antes con `take` o `take_while` |

## Si vienes de JS

| JS | Rust |
|---|---|
| `.reduce((acc, x) => ..., 0)` | `.fold(0, \|acc, x\| ...)` |
| `.some()` / `.every()` | `.any()` / `.all()` |
| `.find()` devuelve `undefined` si no hay | `.find()` devuelve `None` |

## Cómo funciona Rust por dentro

**Todo sale de `next`.** El trait `Iterator` tiene un solo método obligatorio, `next`, y decenas de métodos **por defecto** (`map`, `filter`, `sum`...) escritos usando `next` ([lección 25](../25-traits/README.md)). Por eso, al implementar `next` en `Fibonacci`, recibe todos gratis.

**Sin listas intermedias.** Una cadena `take_while().filter().sum()` se compila al mismo bucle que escribirías a mano, a veces más rápido, porque el compilador puede quitar comprobaciones de límites.

## Resumen

- **Consumidores** (`collect`, `sum`, `count`, `find`...) recorren y dan el resultado. `collect` necesita saber el tipo.
- Hay adaptadores para casi todo: `zip`, `fold`, `flat_map`, `windows`, `partition`...
- Implementar `next` en tu tipo te da todos los adaptadores y consumidores gratis.
- Un iterador infinito se usa con `take` o `take_while`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[`collect`](../../glosario/31-consumidores-iterador-propio/collect.md) · [Consumidor](../../glosario/31-consumidores-iterador-propio/consumidor.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 30 · Iteradores: qué son, map, filter y pereza](../30-iteradores/README.md) · [Índice](../../README.md#hoja-de-ruta) · [32 · Testing →](../32-testing/README.md)
<!-- /nav -->
