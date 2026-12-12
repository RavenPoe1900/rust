# 10 · Tipos básicos: enteros, decimales, bool y char

> Rust Book: capítulo 3.2 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p tipos-basicos` · Tests: `cargo test -p tipos-basicos`

<!-- nav -->
[← 09 · Variables, mut y const](../09-variables/README.md) · [Índice](../../README.md#hoja-de-ruta) · [11 · Tuplas y arrays →](../11-tuplas-arrays/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es un **tipo**, cuándo escribirlo y cuándo lo deduce Rust;
- los **enteros** con signo (`i`) y sin signo (`u`) y sus límites;
- los **decimales** (`f64`), los **booleanos** (`bool`) y los **caracteres** (`char`);
- la división entera, el resto y por qué los decimales no son exactos.

Conviene haber leído la [lección 09](../09-variables/README.md) (variables y `mut`).

---

## Conceptos desde cero

### 1. Qué es un tipo

Un **tipo** dice **qué clase de dato** es un valor: un número entero, un número con decimales, un texto, verdadero/falso... El tipo decide:

- **cuánta memoria** ocupa el valor;
- **qué operaciones** se pueden hacer con él (puedes dividir números, pero no textos).

Rust es muy estricto con los tipos: **nunca convierte uno en otro sin que se lo pidas**. En JavaScript `1 + "1"` da `"11"`; en Rust ni siquiera compila. Esto evita errores silenciosos.

#### Escribir el tipo o dejar que Rust lo deduzca

El tipo de una variable se puede escribir después del nombre con `:` (se llama **anotación de tipo**):

```rust
let edad: u8 = 30;
let precio: f64 = 9.99;
```

Pero casi nunca hace falta, porque Rust **deduce** el tipo mirando el valor (se llama **inferencia de tipos**):

```rust
let edad = 30;      // Rust deduce i32 (el entero por defecto)
let precio = 9.99;  // Rust deduce f64 (el decimal por defecto)
```

Escribirlo es necesario cuando Rust no tiene forma de saber cuál quieres. Lo verás en la [lección 12, sección 3](../12-shadowing-overflow-conversiones/README.md) con `parse`.

### 2. Números enteros

Un **entero** es un número sin decimales: `-3`, `0`, `42`. Rust tiene varios tipos de entero que se diferencian en dos cosas:

- **si admiten negativos**: los que empiezan por `i` (de *integer*) sí; los que empiezan por `u` (de *unsigned*, "sin signo") no;
- **cuánta memoria ocupan**, que decide el rango de números que caben. El número del nombre son los **bits** (1 byte = 8 bits).

| Tipo | Ocupa | Rango |
|---|---|---|
| `u8` | 1 byte | 0 a 255 |
| `i8` | 1 byte | -128 a 127 |
| `u16` / `i16` | 2 bytes | 0 a 65 535 / -32 768 a 32 767 |
| `u32` / `i32` | 4 bytes | 0 a ~4 300 millones / ~-2 100 millones a ~2 100 millones |
| `u64` / `i64` | 8 bytes | números enormes (hasta ~18 trillones) |
| `usize` | 4 u 8 bytes según el ordenador | posiciones y tamaños de listas |

- **`i32`** es el tipo por defecto: si escribes `let x = 5;`, es `i32`.
- **`usize`** es el que Rust usa para **posiciones** dentro de una lista y para **longitudes** (`.len()` devuelve un `usize`).
- Para elegir: usa `i32` salvo que tengas un motivo. Si el valor nunca puede ser negativo y quieres dejarlo claro (una edad, una cantidad), usa un `u`.

Puedes consultar los límites de cada tipo:

```rust
println!("{} {}", i32::MIN, i32::MAX);
println!("{}", u8::MAX);
```

```text
-2147483648 2147483647
255
```

Formas de escribir enteros:

```rust
println!("{}", 1_000_000);  // `_` solo sirve para leerlo mejor → 1000000
println!("{}", 0xff);       // hexadecimal (base 16) → 255
println!("{}", 0b1010);     // binario (base 2) → 10
```

Si un número no cabe en el tipo, el compilador lo detecta:

```rust
let x: u8 = 256;
```

```text
error: literal out of range for `u8`
```

### 3. Decimales, booleanos y caracteres

**Decimales (`f64`, `f32`).** Números con parte decimal. Se escriben con punto, no con coma. `f64` es el tipo por defecto y el más preciso.

```rust
let precio = 9.99;
let temperatura: f64 = -3.5;
```

Cuidado con la **división**: entre enteros, el resultado se **trunca** (se quitan los decimales); entre decimales, no.

```rust
println!("{}", 7 / 2);      // 3   (enteros: se pierde el .5)
println!("{}", 7.0 / 2.0);  // 3.5 (decimales)
println!("{}", 7 % 2);      // 1   (% da el resto de la división)
```

**Booleanos (`bool`).** Solo tienen dos valores: `true` (verdadero) y `false` (falso). Son el resultado de las comparaciones y se usan para tomar decisiones (lo verás con `if` en la [lección 13](../13-condiciones-if/README.md)).

```rust
let activo = true;
let mayor = 10 > 3;   // true
```

**Caracteres (`char`).** **Un solo** carácter: una letra, un número, un símbolo o un emoji. Se escriben con **comillas simples** `' '`. Las comillas dobles `" "` son para texto.

```rust
let letra = 'ñ';
let emoji = '🦀';
println!("{letra} {emoji}");
```

```text
ñ 🦀
```

Si confundes las comillas:

```rust
let c: char = "a";
```

```text
error[E0308]: mismatched types
  |
1 |     let c: char = "a";
  |            ----   ^^^ expected `char`, found `&str`
help: if you meant to write a `char` literal, use single quotes
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p tipos-basicos` y compara lo que sale con el código:

```text
── básico ──
edad = 30, precio = 9.99, total = -42
── intermedio ──
255 1000000 255 10
i32: de -2147483648 a 2147483647
u8:  de 0 a 255
7 / 2 = 3 (división entera), 7 % 2 = 1 (resto)
── avanzado ──
7.0 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004 (los decimales no son exactos)
2.5 true true false
ñ 🦀 ¿'a' es vocal? true ¿'z'? false
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Anotar el tipo (`: u8`) o dejar que Rust lo deduzca |
| 🟡 Intermedio | `intermedio()` | Enteros: `_` para leerlos mejor, hexadecimal, binario, `MIN`/`MAX`, `/` y `%` |
| 🔴 Avanzado | `es_vocal()`, `avanzado()` | Decimales, `bool` (comparaciones y `!`) y `char` |

`es_vocal` usa `||` ("o"): la condición es verdadera si se cumple cualquiera de las comparaciones. Los operadores lógicos se explican en la [lección 13](../13-condiciones-if/README.md). En los tests, `assert_ne!` comprueba que dos valores son **distintos**: sirve para demostrar que `0.1 + 0.2` no es exactamente `0.3`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `expected char, found &str` | `"a"` en lugar de `'a'` | Comillas simples para `char` |
| `literal out of range for u8` | Un número que no cabe en el tipo | Usar un tipo más grande |
| `mismatched types: expected i32, found i64` / `cannot add i64 to i32` | Operar con dos tipos de número distintos | Convertir uno ([lección 12](../12-shadowing-overflow-conversiones/README.md)) |
| `cannot add a float to an integer` | Sumar un entero y un decimal | Escribir el entero como decimal (`2.0`) o convertirlo |

## Cómo funciona Rust por dentro

**Tamaño fijo y el stack.** Todos los tipos de esta lección tienen un **tamaño conocido al compilar**: un `i32` ocupa 4 bytes, un `u8` 1, un `f64` 8, un `bool` 1 y un `char` 4. Por eso Rust los guarda en el **stack**, la zona de memoria de cada función, que es muy rápida y se libera sola al terminar la función. Los tipos que pueden crecer (`String`, `Vec`) necesitan otra zona, el **heap**, que se explica en la [lección 16](../16-ownership/README.md).

**Por qué `0.1 + 0.2` no da `0.3`.** Los decimales se guardan en binario, y `0.1` no se puede escribir exacto en binario (igual que `1/3` no se puede escribir exacto en decimal: `0.333...`). El pequeño error se nota al operar. Por eso los decimales se comparan con un margen, y el dinero se suele guardar en enteros (céntimos).

## Resumen

- Cada valor tiene un **tipo**; Rust casi siempre lo deduce, y se puede anotar con `: tipo`.
- Enteros `i` (con signo) y `u` (sin signo) de 8 a 128 bits; `i32` por defecto. `/` entre enteros descarta los decimales y `%` da el resto.
- `f64` para decimales (no son exactos), `bool` para verdadero/falso y `char` para un carácter (comillas simples).

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Anotación de tipo](../../glosario/10-tipos-basicos/anotacion-de-tipo.md) · [Inferencia de tipos](../../glosario/10-tipos-basicos/inferencia-de-tipos.md) · [Tipo escalar](../../glosario/10-tipos-basicos/tipo-escalar.md) · [Tipo](../../glosario/10-tipos-basicos/tipo.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 09 · Variables, mut y const](../09-variables/README.md) · [Índice](../../README.md#hoja-de-ruta) · [11 · Tuplas y arrays →](../11-tuplas-arrays/README.md)
<!-- /nav -->
