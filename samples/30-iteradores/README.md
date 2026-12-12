# 30 · Iteradores: qué son, map, filter y pereza

> Rust Book: capítulo 13.2 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p iteradores` · Tests: `cargo test -p iteradores`

<!-- nav -->
[← 29 · Closures](../29-closures/README.md) · [Índice](../../README.md#hoja-de-ruta) · [31 · Consumidores, más adaptadores e iterador propio →](../31-consumidores-iterador-propio/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es un **iterador** y cómo funciona por dentro (`next`);
- las tres formas de recorrer: `iter`, `iter_mut` e `into_iter`;
- los **adaptadores** `map` y `filter`;
- por qué los iteradores son **perezosos**.

Conviene haber leído las lecciones [20](../20-colecciones/README.md) (`Vec`) y [29](../29-closures/README.md) (closures).

---

## Conceptos desde cero

### 1. Qué es un iterador

Un **iterador** es algo que **entrega elementos de uno en uno**. Tiene un solo método importante, **`next()`**, que devuelve el siguiente elemento dentro de un `Some`, o `None` cuando ya no quedan:

```rust
let frutas = vec!["manzana", "pera", "uva"];
let mut it = frutas.iter();      // crea un iterador sobre la lista
println!("{:?}", it.next());
println!("{:?}", it.next());
println!("{:?}", it.next());
println!("{:?}", it.next());
```

```text
Some("manzana")
Some("pera")
Some("uva")
None
```

**Analogía:** un dispensador de turnos de la carnicería. Cada vez que tiras (`next`) sale un número; cuando se acaba el rollo, no sale nada (`None`).

El iterador tiene que ser `mut` porque recuerda por dónde va: cada `next()` avanza una posición.

**Ya los usabas sin saberlo:** el bucle `for` funciona con iteradores. Por dentro, llama a `next()` hasta recibir `None`:

```rust
for f in frutas.iter() {
    println!("fruta: {f}");
}
```

```text
fruta: manzana
fruta: pera
fruta: uva
```

Iterador es un trait (`Iterator`), así que muchas cosas lo cumplen: un `Vec`, un rango `1..=10`, las letras de un texto (`.chars()`), las líneas de un archivo...

### 2. Tres formas de recorrer: `iter`, `iter_mut`, `into_iter`

Las tres formas de usar un valor de las lecciones 16–17 (prestar, prestar para cambiar, entregar) también existen al recorrer:

| Método | Qué da cada elemento | La lista después |
|---|---|---|
| `.iter()` | `&T`: un préstamo para **leer** | sigue igual |
| `.iter_mut()` | `&mut T`: un préstamo para **cambiar** | cambiada |
| `.into_iter()` | `T`: el elemento **entregado** | ya no existe (se consumió) |

```rust
let mut v = vec![1, 2, 3];
for x in v.iter_mut() {
    *x *= 10;                    // * para cambiar el valor prestado (lección 17)
}
println!("{:?}", v);

let textos: Vec<String> = v.into_iter().map(|n| format!("#{n}")).collect();
println!("{:?}", textos);        // v ya no se puede usar
```

```text
[10, 20, 30]
["#10", "#20", "#30"]
```

### 3. Adaptadores: `map` y `filter`

Los **adaptadores** toman un iterador y devuelven **otro iterador** transformado. Reciben una closure que dice qué hacer con cada elemento. Los dos más usados:

- **`map`**: transforma cada elemento.
- **`filter`**: deja pasar solo los que cumplen una condición.

```rust
let numeros = vec![1, 2, 3, 4, 5, 6];

let dobles: Vec<i32> = numeros.iter().map(|n| n * 2).collect();
println!("{:?}", dobles);

let pares: Vec<&i32> = numeros.iter().filter(|n| *n % 2 == 0).collect();
println!("{:?}", pares);
```

```text
[2, 4, 6, 8, 10, 12]
[2, 4, 6]
```

**Se encadenan**, uno por línea, y se leen de arriba abajo como una cadena de montaje:

```rust
let resultado: Vec<i32> = numeros
    .iter()                     // 1, 2, 3, 4, 5, 6
    .filter(|n| *n % 2 == 0)    // 2, 4, 6
    .map(|n| n * 10)            // 20, 40, 60
    .collect();                 // [20, 40, 60]
println!("{:?}", resultado);
```

```text
[20, 40, 60]
```

Si vienes de JS, es lo mismo que `numeros.filter(n => n % 2 === 0).map(n => n * 10)`, con una diferencia importante que explica la sección siguiente.

**Sobre los `*`.** `iter()` da referencias (`&i32`), y `filter` presta cada una otra vez (`&&i32`). Por eso aparece `*n` para llegar al número. En `map`, `n * 2` funciona directamente porque Rust sabe multiplicar una referencia a número. Si el compilador se queja de tipos en un `filter`, casi siempre falta un `*`.

### 4. Los iteradores son perezosos

Los adaptadores **no hacen nada por sí solos**. Solo describen el trabajo; el trabajo se hace cuando alguien **pide** los resultados. Esto no imprime nada:

```rust
let numeros = vec![1, 2, 3];
numeros.iter().map(|n| {
    println!("procesando {n}");
    n * 2
});
println!("fin");
```

```text
fin
```

Y el compilador avisa:

```text
warning: unused `Map` that must be used
  |
  = note: iterators are lazy and do nothing unless consumed
```

"Los iteradores son perezosos y no hacen nada si no se consumen". Hace falta un **consumidor** al final (lección 31, sección 1).

**Además, procesan los elementos de uno en uno**, pasando cada uno por toda la cadena antes de empezar con el siguiente:

```rust
let r: Vec<i32> = numeros
    .iter()
    .map(|n| { println!("map {n}"); n * 2 })
    .filter(|n| { println!("filter {n}"); *n > 2 })
    .collect();
println!("{:?}", r);
```

```text
map 1
filter 2
map 2
filter 4
map 3
filter 6
[4, 6]
```

En JS, `.map()` crearía primero un array entero con los tres dobles, y después `.filter()` otro array. En Rust **no se crean listas intermedias**: cada elemento atraviesa la cadena entera. Por eso es tan rápido como un bucle escrito a mano, y por eso se puede trabajar con iteradores **infinitos** (lección 31, sección 3).

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p iteradores` y compara lo que sale con el código:

```text
── básico ──
Some("manzana")
Some("pera")
Some("uva")
None
manzana pera uva 
── intermedio ──
1 2 3 
después de iter_mut: [11, 12, 13]
into_iter + map: ["11", "12", "13"]
── avanzado ──
[4, 16, 36]
sin consumidor no pasa nada
  procesando 1
  procesando 2
  procesando 3
con collect: [2, 4, 6]
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | `next()` a mano hasta `None`, y el mismo recorrido con `for` |
| 🟡 Intermedio | `intermedio()` | `iter()`, `iter_mut()` e `into_iter()` |
| 🔴 Avanzado | `pares_al_cuadrado()`, `avanzado()` | `filter` + `map` + `collect`, y la pereza: un `map` sin consumidor no se ejecuta |

`_sin_consumir` empieza por `_` para que el compilador no avise de que no se usa. Aun así, el compilador avisaría si quitaras el `let _sin_consumir =`: un `map` que nadie consume es casi siempre un error.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `unused Map that must be used` (aviso) | Adaptadores sin consumidor | Añadir `collect`, `sum`, `for`... |
| `expected i32, found &i32` / `&&i32` en un `filter` | Las referencias de `iter()` y `filter` | Añadir `*` o `**`, o usar el patrón `|&x|` |
| `E0382: borrow of moved value` después de `into_iter()` | `into_iter()` consume la lista | Usar `iter()` si la necesitas después |

## Si vienes de JS

| JS | Rust |
|---|---|
| `.map().filter()` crea un array en cada paso | `.map().filter()` no crea nada hasta `collect` |
| `for (const x of lista)` | `for x in lista.iter()` |

## Cómo funciona Rust por dentro

**Un adaptador es un envoltorio.** `numeros.iter().map(f).filter(g)` construye un valor `Filter<Map<Iter, F>, G>`: un iterador dentro de otro. Cuando el consumidor llama a `next()` del de fuera, este llama al de dentro, y así hasta la lista. Nada se calcula hasta esa primera llamada.

## Resumen

- **Iterador** = entrega elementos de uno en uno con `next()` → `Some(x)` o `None`. `for` lo usa por dentro.
- `iter()` presta, `iter_mut()` presta para cambiar, `into_iter()` entrega.
- **Adaptadores** (`map`, `filter`) devuelven otro iterador; son **perezosos**: no hacen nada sin un consumidor.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Adaptador de iterador](../../glosario/30-iteradores/adaptador-de-iterador.md) · [Evaluación perezosa (lazy)](../../glosario/30-iteradores/evaluacion-perezosa-lazy.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 29 · Closures](../29-closures/README.md) · [Índice](../../README.md#hoja-de-ruta) · [31 · Consumidores, más adaptadores e iterador propio →](../31-consumidores-iterador-propio/README.md)
<!-- /nav -->
