# 06 · Más detalles sobre funciones

> Rust Book: capítulos 3.3 y 14.2 (comentarios de documentación) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p mas-sobre-funciones` · Tests: `cargo test -p mas-sobre-funciones`

<!-- nav -->
[← 05 · Funciones como valores](../05-funciones-como-valores/README.md) · [Índice](../../README.md#hoja-de-ruta) · [07 · Macros y formato de texto →](../07-macros-y-formato/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- que el orden en que escribes las funciones no importa;
- a escribir funciones dentro de funciones, y por qué no ven las variables de fuera;
- la diferencia entre un **aviso** y un **error** del compilador;
- por qué Rust no tiene sobrecarga ni parámetros opcionales;
- a documentar funciones con `///`;
- qué significan `-> !` y `todo!()`.

Conviene haber leído las lecciones [02](../02-funciones/README.md) a [05](../05-funciones-como-valores/README.md).

---

## Conceptos desde cero

Esta lección reúne detalles sueltos sobre funciones que no caben en las anteriores, pero que te vas a encontrar pronto. Todos los ejemplos están probados.

### 1. El orden en que escribes las funciones no importa

Puedes llamar a una función que está escrita **más abajo** en el archivo. Rust lee el archivo entero antes de compilar, así que sabe que existe:

```rust
fn main() {
    saludar();
}

fn saludar() {
    println!("Puedo usarse antes de estar escrita");
}
```

```text
Puedo usarse antes de estar escrita
```

Por eso es habitual poner `main` arriba (lo primero que lee una persona) y las funciones auxiliares debajo. Ojo: esto vale para **funciones**, no para **variables**. Una variable solo existe **después** de su `let` (regla 1 de la [lección 03](../03-ambito/README.md)).

### 2. Funciones dentro de funciones

Se puede escribir una función **dentro** de otra. Solo se puede usar desde dentro de esa función: es una forma de tener una función auxiliar "privada".

```rust
fn main() {
    fn al_cuadrado(n: i32) -> i32 {
        n * n
    }
    println!("{}", al_cuadrado(7));
}
```

```text
49
```

**Pero no ve las variables de la función de fuera.** Aunque esté escrita dentro, una `fn` sigue siendo "su propio mundo" (regla 2 de la [lección 03](../03-ambito/README.md)):

```rust
fn main() {
    let factor = 3;
    fn multiplicar(n: i32) -> i32 {
        n * factor
    }
    println!("{}", multiplicar(2));
}
```

```text
error[E0434]: can't capture dynamic environment in a fn item
 --> src/main.rs:4:13
  |
4 |         n * factor
  |             ^^^^^^
  |
  = help: use the `|| { ... }` closure form instead
```

*can't capture dynamic environment in a fn item* significa "una `fn` no puede atrapar (*capture*) variables de su alrededor". Hay dos soluciones:
- pasar `factor` como **parámetro**: `fn multiplicar(n: i32, factor: i32) -> i32`;
- usar un **closure**, que sí puede usar variables de fuera. El propio compilador lo sugiere (`use the || { ... } closure form`): `let multiplicar = |n| n * factor;`. Los closures se explican en la [lección 29](../29-closures/README.md).

### 3. Nombres de funciones: `snake_case`

Las funciones y variables se escriben en **minúsculas con `_` entre palabras** (se llama *snake_case*, "estilo serpiente"). Si no lo haces, el programa funciona, pero el compilador avisa:

```rust
fn SumarNumeros(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", SumarNumeros(1, 2));
}
```

```text
warning: function `SumarNumeros` should have a snake case name
 --> src/main.rs:1:4
  |
1 | fn SumarNumeros(a: i32, b: i32) -> i32 {
  |    ^^^^^^^^^^^^ help: convert the identifier to snake case: `sumar_numeros`

3
```

El `3` del final demuestra que se ejecutó. Las mayúsculas al principio (`SumarNumeros`) se reservan para los **tipos**, que verás en la [lección 18](../18-structs/README.md).

### 4. Avisos y errores no son lo mismo

| | **Error** (*error*) | **Aviso** (*warning*) |
|---|---|---|
| ¿Se genera el programa? | **No** | **Sí** |
| Qué significa | El código está mal y no se puede traducir | El código funciona, pero probablemente hay un descuido |
| Ejemplo | Falta un argumento | Una variable que nadie usa |

Rust avisa de lo que **creas y no usas**, porque suele ser un olvido:

```rust
fn sin_usar() {
    println!("nadie me llama");
}

fn main() {
    let x = 5;
    let _y = 6;
    println!("hola");
}
```

```text
warning: unused variable: `x`
 --> src/main.rs:6:9
  |
6 |     let x = 5;
  |         ^ help: if this is intentional, prefix it with an underscore: `_x`

warning: function `sin_usar` is never used
 --> src/main.rs:1:4
  |
1 | fn sin_usar() {
  |    ^^^^^^^^

hola
```

- `unused variable`: variable creada y nunca usada.
- `is never used`: función escrita y nunca llamada (se llama "código muerto", *dead code*).
- `_y` **no** genera aviso: un nombre que empieza por `_` le dice al compilador "sé que no la uso, es a propósito".

No ignores los avisos: muchas veces señalan un error real (por ejemplo, calculaste un valor y olvidaste usarlo).

### 5. No hay dos funciones con el mismo nombre

En otros lenguajes puedes tener varias funciones `sumar` que se diferencian por los tipos de sus parámetros (se llama **sobrecarga**). En Rust, **no**:

```rust
fn sumar(a: i32, b: i32) -> i32 { a + b }
fn sumar(a: f64, b: f64) -> f64 { a + b }
```

```text
error[E0428]: the name `sumar` is defined multiple times
 --> src/main.rs:2:1
  |
1 | fn sumar(a: i32, b: i32) -> i32 { a + b }
  | ------------------------------- previous definition of the value `sumar` here
2 | fn sumar(a: f64, b: f64) -> f64 { a + b }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `sumar` redefined here
```

La solución sencilla es usar nombres distintos: `sumar_enteros` y `sumar_decimales`. (Hay una forma de escribir **una** función que sirva para varios tipos, los **genéricos**: [lección 26](../26-genericos/README.md).)

### 6. No hay parámetros opcionales

Tampoco se puede dejar un parámetro sin pasar ni darle un valor "por defecto", como en JavaScript (`function saludar(nombre, saludo = "Hola")`). Hay que pasar **todos**:

```rust
fn saludar(nombre: &str, saludo: &str) {
    println!("{saludo}, {nombre}");
}

fn main() {
    saludar("Ana");
}
```

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
 --> src/main.rs:6:5
  |
6 |     saludar("Ana");
  |     ^^^^^^^------- argument #2 of type `&str` is missing
  |
help: provide the argument
  |
6 |     saludar("Ana", /* &str */);
  |                  ++++++++++++
```

Si un dato puede faltar, se usa el tipo `Option`, que significa "puede haber un valor o no" ([lección 19](../19-enums/README.md)). Otra opción es tener dos funciones: `saludar(nombre)` que llama a `saludar_con(nombre, "Hola")`.

### 7. Comentarios de documentación: `///`

Un comentario con **tres** barras, justo encima de una función, es su **documentación**. Explica para qué sirve la función a quien la vaya a usar:

```rust
/// Devuelve el doble de `n`.
///
/// Ejemplo: `doble(4)` devuelve `8`.
fn doble(n: i32) -> i32 {
    n * 2
}
```

- Muchos editores (como VS Code con rust-analyzer) muestran ese texto al pasar el ratón por encima de `doble`, en cualquier parte del código.
- `cargo doc --open` genera una página web con la documentación de todo el proyecto y la abre en el navegador. Es el mismo formato que tiene la documentación oficial de Rust y de todas sus librerías.
- Se puede usar formato Markdown: `` `código` ``, **negrita**, listas...

### 8. Funciones que nunca terminan: `-> !`

Algunas funciones **nunca devuelven** nada porque siempre detienen el programa. Su tipo de retorno es `!` (se lee "nunca", *never*):

```rust
fn fallar(mensaje: &str) -> ! {
    panic!("{mensaje}");
}

fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 {
        fallar("no se puede dividir entre cero");
    }
    a / b
}

fn main() {
    println!("{}", dividir(10, 2));
    println!("{}", dividir(1, 0));
}
```

```text
5

thread 'main' panicked at src/main.rs:2:5:
no se puede dividir entre cero
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

- `panic!` es una macro que **detiene el programa** mostrando un mensaje. Se usa para situaciones que no deberían ocurrir nunca. Los errores "normales" se manejan de otra forma ([lección 21](../21-errores/README.md)).
- `-> !` le dice al compilador que después de llamar a `fallar` el programa no sigue. Por eso, dentro del `if`, no hace falta devolver ningún número.

### 9. Dejar una función para luego: `todo!()`

Cuando estás diseñando un programa, a veces quieres escribir **la primera línea** de una función (nombre, parámetros, tipo) y rellenar el cuerpo más tarde. `todo!()` (por hacer) hace que el código **compile** mientras tanto:

```rust
fn calcular_envio(peso: f64) -> f64 {
    todo!()
}

fn main() {
    println!("empiezo");
    let coste = calcular_envio(2.5);
    println!("{coste}");
}
```

```text
warning: unused variable: `peso`
...
empiezo

thread 'main' panicked at src/main.rs:2:5:
not yet implemented
```

El programa compila (con un aviso: `peso` aún no se usa) y funciona **hasta** que llega a la función sin terminar. Ahí se detiene con *not yet implemented* ("todavía no implementado"). Así no se te olvida terminarla.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p mas-sobre-funciones` y compara lo que sale con el código:

```text
── básico ──
Puedo usarse antes de estar escrita
── intermedio ──
area_circulo(2.0) = 12.57
Hola, Ana
Buenos días, Luis
── avanzado ──
dividir(10, 2) = 5
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()`, `saludar()` | Llamar a una función escrita más abajo |
| 🟡 Intermedio | `area_circulo()`, `saludar_con()`, `saludar_a()`, `intermedio()` | Documentación con `///`, una función interior y una alternativa a los parámetros opcionales |
| 🔴 Avanzado | `fallar()`, `dividir()`, `calcular_envio()`, `avanzado()` | `-> !` y `panic!`, y una función pendiente con `todo!()` |

`#[allow(dead_code)]` encima de `calcular_envio` le dice al compilador que no avise de que nadie la llama. El último test usa `#[should_panic]`: pasa si la función detiene el programa con ese mensaje (se explica en la [lección 32](../32-testing/README.md)). Prueba `cargo doc -p mas-sobre-funciones --open` para ver la documentación de `area_circulo`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `can't capture dynamic environment in a fn item` | Una `fn` interior usa una variable de la función de fuera | Pasarla como parámetro o usar un closure |
| `the name 'x' is defined multiple times` | Dos funciones con el mismo nombre | Usar nombres distintos |
| `warning: function 'X' should have a snake case name` | Nombre de función con mayúsculas | Escribirlo en `snake_case` |
| `warning: unused variable` / `is never used` | Algo creado y nunca usado | Usarlo, borrarlo, o empezar su nombre por `_` si es a propósito |
| `not yet implemented` | Se llamó a una función con `todo!()` | Terminar la función |

## Resumen

- Las funciones se pueden usar antes de estar escritas; las variables, no.
- Una `fn` dentro de otra no ve sus variables; un closure sí.
- Un **aviso** deja compilar; un **error**, no. No ignores los avisos.
- No hay sobrecarga ni parámetros opcionales: se usan nombres distintos, genéricos u `Option`.
- `///` documenta, `-> !` marca funciones que nunca vuelven y `todo!()` deja una función pendiente.

---

<!-- nav -->
[← 05 · Funciones como valores](../05-funciones-como-valores/README.md) · [Índice](../../README.md#hoja-de-ruta) · [07 · Macros y formato de texto →](../07-macros-y-formato/README.md)
<!-- /nav -->
