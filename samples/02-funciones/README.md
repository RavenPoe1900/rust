# 02 · Funciones

> Rust Book: capítulo 3.3 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p funciones` · Tests: `cargo test -p funciones`

<!-- nav -->
[← 01 · Hola mundo: programa, comentarios, variables y tipos](../01-hola-mundo/README.md) · [Índice](../../README.md#hoja-de-ruta) · [03 · Ámbito (scope): dónde existe cada variable →](../03-ambito/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es una **función** y para qué sirve;
- las partes de una función: nombre, parámetros con tipo, tipo de retorno y cuerpo;
- cómo **llamar** a una función y usar lo que devuelve;
- por qué la última línea **sin `;`** es el valor que se devuelve, y cuándo usar `return`;
- los tres errores más típicos con funciones y cómo leer el mensaje del compilador.

Conviene haber leído la [lección 01](../01-hola-mundo/README.md): variables, `println!` y tipos básicos.

---

## Conceptos desde cero

### 1. Qué es

Una **función** es un bloque de código con nombre que escribes **una vez** y puedes usar (**llamar**) **muchas veces**. Sirve para no repetir código y para dar nombre a una tarea.

Piensa en una función como en una **receta de cocina**:
- tiene un **nombre** ("tortilla");
- recibe **ingredientes** (los **parámetros**: huevos, patatas);
- sigue unos **pasos** (el **cuerpo**: el código entre `{ }`);
- y entrega un **resultado** (el **valor de retorno**: la tortilla).

### 2. Partes de una función

```text
fn  sumar  (a: i32, b: i32)  ->  i32   {  a + b  }
│   │       │                    │        │
│   │       │                    │        └─ cuerpo: lo que hace
│   │       │                    └─ tipo del resultado que devuelve
│   │       └─ parámetros: datos que recibe, cada uno con su tipo
│   └─ nombre de la función
└─ palabra clave que significa "aquí empieza una función"
```

Para **usarla** (llamarla) se escribe su nombre y, entre paréntesis, los valores que recibe (los **argumentos**):

```rust
let resultado = sumar(2, 3); // resultado vale 5
```

### 3. Ejemplo 1: función sin parámetros ni resultado

Solo hace algo (imprimir). Se puede llamar las veces que quieras.

```rust
fn saludar() {
    println!("¡Hola!");
}

fn main() {
    saludar();
    saludar();
}
```

```text
¡Hola!
¡Hola!
```

### 4. Ejemplo 2: función con un parámetro

El parámetro `nombre` es como una variable que se rellena con el valor que pasas al llamar. `&str` es su tipo: texto.

```rust
fn saludar_a(nombre: &str) {
    println!("¡Hola, {nombre}!");
}

fn main() {
    saludar_a("Ana");
    saludar_a("Luis");
}
```

```text
¡Hola, Ana!
¡Hola, Luis!
```

### 5. Ejemplo 3: función que devuelve un resultado

`-> i32` dice "esta función devuelve un número entero". La **última línea sin `;`** es lo que devuelve.

```rust
fn doble(n: i32) -> i32 {
    n * 2
}

fn main() {
    let resultado = doble(21);
    println!("{resultado}");
    println!("{}", doble(5)); // también se puede usar directamente
}
```

```text
42
10
```

### 6. Ejemplo 4: varios parámetros

Se separan con comas, y al llamar se pasan en el mismo orden.

```rust
fn area(ancho: i32, alto: i32) -> i32 {
    ancho * alto
}

fn main() {
    let a = area(3, 4);
    println!("Área: {a}");
}
```

```text
Área: 12
```

### 7. Ejemplo 5: funciones que usan otras funciones

Así se construyen los programas: tareas pequeñas que se combinan en tareas más grandes.

```rust
fn precio_con_iva(precio: f64) -> f64 {
    precio * 1.21
}

fn ticket(producto: &str, precio: f64) -> String {
    let total = precio_con_iva(precio); // llama a la otra función
    format!("{producto}: {total:.2} €")
}

fn main() {
    println!("{}", ticket("Teclado", 50.0));
}
```

```text
Teclado: 60.50 €
```

### 8. Ejemplo 6: salir antes con `return`

Normalmente no se escribe `return`: se devuelve la última línea. `return` solo se usa para **salir antes** de llegar al final. (El `if` se explica en la [lección 13](../13-condiciones-if/README.md); aquí significa "si n es menor que 0".)

```rust
fn absoluto(n: i32) -> i32 {
    if n < 0 {
        return -n; // sale aquí y devuelve -n
    }
    n // si no salió antes, devuelve n
}

fn main() {
    println!("{} {}", absoluto(-7), absoluto(3));
}
```

```text
7 3
```

### 9. Reglas que hay que recordar

1. Los **parámetros siempre llevan tipo**: `fn doble(n: i32)`, nunca `fn doble(n)`.
2. Si la función devuelve algo, el tipo va después de `->`.
3. Lo que se devuelve es la **última línea sin `;`**.
4. Al llamarla hay que pasar **exactamente** el número de argumentos que pide, del tipo correcto.

### 10. Errores típicos con funciones

**Poner `;` en la línea que se devuelve.** El `;` convierte la línea en una instrucción que "no devuelve nada", y la función ya no devuelve el número que prometió:

```rust
fn doble(n: i32) -> i32 {
    n * 2;
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:1:21
  |
1 | fn doble(n: i32) -> i32 {
  |    -----            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     n * 2;
  |          - help: remove this semicolon to return this value
```

El compilador incluso te dice la solución: `remove this semicolon` (quita el punto y coma). `()` es la forma de Rust de decir "nada".

**Olvidar el tipo de un parámetro:**

```rust
fn doble(n) -> i32 { n * 2 }
```

```text
error: expected one of `:`, `@`, or `|`, found `)`
help: if this is a parameter name, give it a type
  |
1 | fn doble(n: TypeName) -> i32 { n * 2 }
```

**Pasar un número de argumentos distinto del que pide:**

```rust
fn sumar(a: i32, b: i32) -> i32 { a + b }

fn main() {
    sumar(1); // falta el segundo número
}
```

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  |
2 |     sumar(1);
  |     ^^^^^--- argument #2 of type `i32` is missing
```

Fíjate en este último: **una función recibe siempre el mismo número de argumentos**. Es la clave para entender por qué existen las macros ([lección 07](../07-macros-y-formato/README.md)).

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p funciones` y compara lo que sale con el código:

```text
── básico ──
¡Hola!
¡Hola, Ana!
¡Hola, Luis!
── intermedio ──
doble(21) = 42
sumar(2, 3) = 5
area(3, 4) = 12
Hola, Cargo!
── avanzado ──
Teclado: 60.50 €
absoluto(-7) = 7, absoluto(3) = 3
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `saludar()`, `saludar_a()`, `basico()` | Funciones sin resultado, con y sin parámetro |
| 🟡 Intermedio | `doble()`, `sumar()`, `area()`, `saludo()`, `intermedio()` | Funciones que devuelven un valor con `->` y la última línea sin `;` |
| 🔴 Avanzado | `precio_con_iva()`, `ticket()`, `absoluto()`, `avanzado()` | Una función que usa otra, y `return` para salir antes |

`absoluto` usa `if`, que se explica en la [lección 13](../13-condiciones-if/README.md): aquí significa "si `n` es menor que 0". Los tests comprueban cada función con varios valores, incluidos casos límite como `absoluto(0)`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `expected i32, found ()` + `remove this semicolon` | `;` en la línea que debe devolverse | Quitar el `;` de la última línea |
| `expected one of ':' ...` en los parámetros | Parámetro sin tipo | Añadir el tipo: `n: i32` |
| `this function takes 2 arguments but 1 argument was supplied` | Número de argumentos incorrecto | Pasar todos los que pide la función, en orden |

## Resumen

- Una **función** (`fn`) es un bloque con nombre que se escribe una vez y se llama muchas veces.
- Los **parámetros** siempre llevan tipo; el tipo del resultado va después de `->`.
- Se devuelve la **última línea sin `;`**; `return` solo hace falta para salir antes.
- Al llamarla hay que pasar exactamente los argumentos que pide, del tipo correcto.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Expresión](../../glosario/02-funciones/expresion.md) · [Función](../../glosario/02-funciones/funcion.md) · [Retorno implícito](../../glosario/02-funciones/retorno-implicito.md) · [Sentencia](../../glosario/02-funciones/sentencia.md) · [Tipo unitario `()`](../../glosario/02-funciones/tipo-unitario.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 01 · Hola mundo: programa, comentarios, variables y tipos](../01-hola-mundo/README.md) · [Índice](../../README.md#hoja-de-ruta) · [03 · Ámbito (scope): dónde existe cada variable →](../03-ambito/README.md)
<!-- /nav -->
