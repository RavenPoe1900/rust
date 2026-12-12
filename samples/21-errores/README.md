# 21 · Manejo de errores

> Rust Book: capítulo 9 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p errores` · Tests: `cargo test -p errores`

<!-- nav -->
[← 20 · Colecciones: Vec, String, HashMap](../20-colecciones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [22 · Módulos y visibilidad →](../22-modulos/README.md)
<!-- /nav -->

## Qué vas a aprender

- los dos tipos de error: los **bugs** (`panic!`) y los **fallos esperados** (`Result`);
- qué es **`Result`** (`Ok` / `Err`) y en qué se parece y se diferencia de `Option`;
- cómo tratar un `Result`: `match`, `if let`, `unwrap_or`, `unwrap`, `expect`;
- cómo escribir funciones que **devuelven errores**;
- el operador **`?`**, que pasa el error hacia arriba en una sola línea;
- qué es un **trait**;
- cómo crear **tus propios tipos de error** y por qué `From` hace que `?` los convierta solo;
- `Box<dyn Error>` y un `main` que devuelve `Result`.

Conviene haber leído las lecciones [18](../18-structs/README.md) (structs, `impl`, `Display`) y [19](../19-enums/README.md) (enums, `Option`, `?` con `Option`).

---

## Conceptos desde cero

### 1. Dos clases de errores

No todos los errores son iguales. Piensa en un cajero automático:

- **Errores esperados**: el usuario mete un PIN incorrecto, no tiene saldo, el billete se atasca. Son situaciones **normales** que el programa debe saber tratar: mostrar un mensaje, pedir otra vez el PIN...
- **Bugs**: el programa calcula un saldo negativo imposible, o intenta leer la posición 10 de una lista de 3. Son **errores de programación**: algo que nunca debería pasar si el código fuera correcto.

Rust los separa con dos herramientas distintas:

| Clase | Ejemplos | Herramienta | Qué hace |
|---|---|---|---|
| Esperado (recuperable) | texto que no es un número, archivo que no existe, red caída | **`Result`** | devuelve el error como un valor para que alguien decida qué hacer |
| Bug (irrecuperable) | posición fuera de rango, un estado "imposible" | **`panic!`** | detiene el programa con un mensaje |

**Rust no tiene excepciones** (`throw` / `try` / `catch`). Los errores esperados son **valores normales** que una función devuelve, y el tipo de la función avisa de que puede fallar.

### 2. `panic!`: detener el programa ante un bug

`panic!` detiene el programa inmediatamente y muestra un mensaje (con formato, como `println!`):

```rust
let v = vec![1];
let i = 2;
if i > v.len() {
    panic!("índice {} fuera de la lista de {} elementos", i, v.len());
}
```

```text
thread 'main' panicked at src/main.rs:4:5:
índice 2 fuera de la lista de 1 elementos
```

Ya has visto panics que provoca Rust solo: una posición que no existe en una lista, un overflow en modo debug, o `unwrap()` sobre un `None`.

**Cuándo usar `panic!`:** solo para situaciones que indican un **bug**, en las que seguir sería peor que parar. **Nunca** para errores que pueden pasar en el uso normal: un usuario que escribe mal su edad no es motivo para cerrar el programa.

### 3. `Result`: un resultado que puede ser un error

`Result` es un enum de la librería estándar (como `Option`) con dos variantes:

```rust
enum Result<T, E> {
    Ok(T),    // salió bien, y este es el resultado
    Err(E),   // salió mal, y este es el error
}
```

`T` es el tipo del resultado y `E` el tipo del error. `Result<i32, String>` significa "un número si sale bien, o un texto explicando el error si sale mal".

**Comparado con `Option`:**

| | `Option<T>` | `Result<T, E>` |
|---|---|---|
| Caso bueno | `Some(valor)` | `Ok(valor)` |
| Caso malo | `None` (no dice por qué) | `Err(error)` (**dice qué falló**) |
| Úsalo cuando | que falte el valor es normal (buscar algo que no está) | algo **falló** y conviene saber por qué |

Ya has usado funciones que devuelven `Result`: `"42".parse::<i32>()` devuelve `Ok(42)`, y `"abc".parse::<i32>()` devuelve `Err(...)` con la causa.

Igual que con `Option`, un `Result<i32, String>` **no es** un `i32`; hay que comprobarlo antes de usarlo:

```rust
let r = dividir(4, 2);
println!("{}", r + 1);
```

```text
error[E0369]: cannot add `{integer}` to `Result<i32, String>`
```

Y si llamas a una función que devuelve `Result` e **ignoras** el resultado, el compilador avisa, porque podrías estar ignorando un error:

```text
warning: unused `Result` that must be used
  = note: this `Result` may be an `Err` variant, which should be handled
```

### 4. Tratar un `Result`

Las mismas herramientas que con `Option` (lección 19):

**`match`**: tratas los dos casos.

```rust
match "42".parse::<i32>() {
    Ok(n) => println!("número: {n}"),
    Err(e) => println!("error: {e}"),
}
match "abc".parse::<i32>() {
    Ok(n) => println!("número: {n}"),
    Err(e) => println!("error: {e}"),
}
```

```text
número: 42
error: invalid digit found in string
```

**`if let`**: solo te interesa un caso.

```rust
if let Err(e) = dividir(5, 0) {
    println!("falló: {e}");
}
```

**`unwrap_or(valor)`**: si es un error, usa un valor por defecto. **`is_ok()` / `is_err()`**: solo preguntar.

```rust
println!("{}", dividir(9, 3).unwrap_or(0));   // 3
println!("{}", dividir(9, 0).unwrap_or(0));   // 0
println!("{}", dividir(9, 0).is_err());       // true
```

**`unwrap()` / `expect("...")`**: sacan el valor o **detienen el programa** si es `Err`. El mensaje incluye el error:

```rust
let n: i32 = "abc".parse().unwrap();
```

```text
thread 'main' panicked at src/main.rs:1:40:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

```rust
let n: i32 = "abc".parse().expect("la configuración debe tener un número");
```

```text
thread 'main' panicked at src/main.rs:1:40:
la configuración debe tener un número: ParseIntError { kind: InvalidDigit }
```

Igual que con `Option`: solo en tests, pruebas rápidas o cuando sea imposible que falle.

### 5. Escribir funciones que devuelven errores

Una función que puede fallar declara `Result` como tipo de retorno y devuelve `Ok(...)` o `Err(...)`:

```rust
fn dividir(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("no se puede dividir entre cero"))
    } else {
        Ok(a / b)
    }
}

println!("{:?} {:?}", dividir(10, 2), dividir(1, 0));
match dividir(1, 0) {
    Ok(r) => println!("resultado: {r}"),
    Err(e) => println!("error: {e}"),
}
```

```text
Ok(5) Err("no se puede dividir entre cero")
error: no se puede dividir entre cero
```

Quien llama a `dividir` **ve en la firma** que puede fallar, y el compilador le obliga a tenerlo en cuenta. Con excepciones, nada en `function dividir(a, b)` te avisaría.

### 6. El operador `?`: pasar el error hacia arriba

Muchas veces, si algo falla dentro de tu función, lo que quieres es **devolver ese mismo error** a quien te llamó y dejar que él decida. Escrito a mano, es largo:

```rust
fn sumar_textos(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = match a.trim().parse() {
        Ok(v) => v,
        Err(e) => return Err(e),   // si falla, devuelvo el error
    };
    let y: i32 = match b.trim().parse() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    Ok(x + y)
}
```

El operador **`?`** hace exactamente eso en un solo carácter: "si es `Ok`, saca el valor y sigue; si es `Err`, **devuelve el error ahora mismo**":

```rust
use std::num::ParseIntError;

fn sumar_textos(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?;
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

println!("{:?} {:?}", sumar_textos("2", " 3 "), sumar_textos("2", "x"));
```

```text
Ok(5) Err(ParseIntError { kind: InvalidDigit })
```

(`ParseIntError` es el tipo de error que devuelve `parse` al convertir a entero; `use` lo trae para poder escribirlo, lección 23.)

Es el equivalente a dejar que una excepción "suba" en otros lenguajes, pero **visible**: cada `?` marca un punto donde la función puede terminar con error.

`?` solo se puede usar dentro de funciones que devuelven `Result` (u `Option`):

```rust
fn leer(t: &str) -> i32 {
    let n: i32 = t.parse()?;
    n
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option`
  |
1 | fn leer(t: &str) -> i32 {
  | ----------------------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = t.parse()?;
  |                           ^ cannot use the `?` operator in a function that returns `i32`
```

### 7. Transformar errores y resultados

**De `Option` a `Result` con `ok_or`**: cuando un valor que falta es en realidad un error y quieres explicar por qué:

```rust
fn buscar_precio(p: &str) -> Option<u32> {
    match p { "pan" => Some(100), "leche" => Some(250), _ => None }
}

fn precio_o_error(p: &str) -> Result<u32, String> {
    buscar_precio(p).ok_or(format!("producto '{p}' no existe"))
}

println!("{:?} {:?}", precio_o_error("pan"), precio_o_error("café"));
```

```text
Ok(100) Err("producto 'café' no existe")
```

**`map`**: transforma el valor si es `Ok` (el error pasa intacto). **`map_err`**: transforma el error si es `Err`.

```rust
println!("{:?}", dividir(10, 2).map(|n| n * 2));
println!("{:?}", sumar_textos("x", "1").map_err(|e| format!("falló: {e}")));
```

```text
Ok(10)
Err("falló: invalid digit found in string")
```

(`|n| n * 2` es una closure, una función corta escrita en el momento; lección 29.)

### 8. Qué es un trait

Antes de crear errores propios hace falta un concepto que ya has rozado con `Display` y `derive`: el **trait**.

Un **trait** es una lista de **capacidades** (métodos) que un tipo puede comprometerse a tener. Es como un **contrato** o una **certificación**: "todo tipo que tenga el trait `Sonido` sabe hacer `sonido()`". Si vienes de TypeScript, es parecido a una `interface`.

```rust
trait Sonido {
    fn sonido(&self) -> String;                      // obligatorio: cada tipo lo escribe
    fn hablar(&self) {                               // con versión por defecto: gratis
        println!("Hace: {}", self.sonido());
    }
}

struct Gato;
struct Perro;

impl Sonido for Gato {
    fn sonido(&self) -> String { String::from("miau") }
}

impl Sonido for Perro {
    fn sonido(&self) -> String { String::from("guau") }
}

Gato.hablar();
Perro.hablar();
```

```text
Hace: miau
Hace: guau
```

- `trait Sonido { ... }` **define** el contrato.
- `impl Sonido for Gato { ... }` dice "`Gato` cumple el contrato", y escribe los métodos que exige.
- Los métodos con cuerpo en el trait (`hablar`) se obtienen **gratis** al cumplirlo.

La librería estándar define muchos traits, y ya los has usado: `Display` ("se puede mostrar con `{}`"), `Debug` (`{:?}`), `Clone`, `PartialEq`... `#[derive(...)]` no es más que una forma de cumplir algunos de ellos automáticamente. Los traits se estudian a fondo en la [lección 25](../25-traits/README.md).

### 9. Tus propios tipos de error

En una aplicación real, una función puede fallar por **varios motivos**. Lo ideal es un **enum** con un caso por cada motivo (lección 19). Por ejemplo, al leer una edad escrita por el usuario:

```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum ErrorEdad {
    Vacia,                       // no escribió nada
    NoNumerica(ParseIntError),   // no es un número (guarda el error original)
    FueraDeRango(u32),           // es un número, pero imposible (guarda cuál)
}
```

Para que sea un error "de verdad" se le añaden dos traits:

**`Display`**: el mensaje para el usuario (lección 18).

```rust
impl fmt::Display for ErrorEdad {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorEdad::Vacia => write!(f, "la edad está vacía"),
            ErrorEdad::NoNumerica(e) => write!(f, "la edad no es un número: {e}"),
            ErrorEdad::FueraDeRango(n) => write!(f, "edad fuera de rango: {n}"),
        }
    }
}
```

**`Error`**: el trait estándar que marca "esto es un tipo de error". Con una línea basta:

```rust
impl std::error::Error for ErrorEdad {}
```

#### `From`: que `?` convierta los errores solo

Dentro de `parsear_edad`, `parse` devuelve un `ParseIntError`, pero la función devuelve `ErrorEdad`. Son tipos distintos, así que `?` no sabe convertir uno en otro:

```rust
fn parsear_edad(texto: &str) -> Result<u32, ErrorEdad> {
    let edad = texto.parse::<u32>()?;
    Ok(edad)
}
```

```text
error[E0277]: `?` couldn't convert the error to `ErrorEdad`
  |
1 | fn parsear_edad(texto: &str) -> Result<u32, ErrorEdad> {
  |                                 ---------------------- expected `ErrorEdad` because of this
2 |     let edad = texto.parse::<u32>()?;
  |                ------------------- ^ the trait `From<ParseIntError>` is not implemented for `ErrorEdad`
  |                |
  |                this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
note: `ErrorEdad` needs to implement `From<ParseIntError>`
```

El mensaje da la pista: `ErrorEdad` necesita implementar el trait **`From<ParseIntError>`**, que es lo que usa `?` para convertir errores. Implementándolo, le enseñas a convertir un `ParseIntError` en un `ErrorEdad`:

```rust
impl From<ParseIntError> for ErrorEdad {
    fn from(e: ParseIntError) -> Self {
        ErrorEdad::NoNumerica(e)
    }
}
```

Y ahora `?` funciona:

```rust
fn parsear_edad(texto: &str) -> Result<u32, ErrorEdad> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(ErrorEdad::Vacia);
    }
    let edad: u32 = texto.parse()?;        // ParseIntError → ErrorEdad::NoNumerica, automático
    if edad > 150 {
        return Err(ErrorEdad::FueraDeRango(edad));
    }
    Ok(edad)
}

for entrada in ["30", "", "abc", "200"] {
    match parsear_edad(entrada) {
        Ok(e) => println!("'{entrada}' → {e}"),
        Err(e) => println!("'{entrada}' → ERROR: {e}"),
    }
}
```

```text
'30' → 30
'' → ERROR: la edad está vacía
'abc' → ERROR: la edad no es un número: invalid digit found in string
'200' → ERROR: edad fuera de rango: 200
```

Quien llame a `parsear_edad` puede hacer `match` sobre el error y reaccionar distinto a cada caso. Con un simple `String` no podría.

### 10. `Box<dyn Error>` y `main` que devuelve `Result`

A veces no te interesa distinguir los errores, solo que "algo falló", por ejemplo en `main` o en una prueba rápida. Para eso existe **`Box<dyn Error>`**, que significa "**cualquier** tipo de error". Con él, `?` acepta errores de cualquier tipo. (`Box` y `dyn` se explican en la [lección 27](../27-dyn-derive-traits-estandar/README.md).)

`main` también puede devolver `Result`. Si devuelve un `Err`, Rust imprime el error y el programa termina con un código de fallo:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "12".parse()?;
    println!("{n}");
    let m: i32 = "doce".parse()?;   // falla: main termina aquí
    println!("{m}");
    Ok(())                          // () = "nada": todo fue bien
}
```

```text
12
Error: ParseIntError { kind: InvalidDigit }
```

**En proyectos reales** se usan dos librerías que ahorran casi todo el código de la sección 9: **`thiserror`** genera `Display`, `Error` y `From` a partir de atributos (para librerías), y **`anyhow`** es un `Box<dyn Error>` mejorado que permite añadir contexto (para aplicaciones). Loco tiene su propio tipo de error, `loco_rs::Error`.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p errores` y compara lo que sale con el código.

| Nivel | Funciones | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | `match` sobre `Result` y `expect` (secciones 3–4) |
| 🟡 Intermedio | `sumar_textos()`, `buscar_precio()`, `intermedio()` | `?`, `ok_or`, `map`, `unwrap_or` y `map_err` (secciones 6–7) |
| 🔴 Avanzado | `ErrorEdad`, `parsear_edad()`, `avanzado()`, `main()` | Error propio con `Display`, `Error` y `From`; `Box<dyn Error>`; `main` con `Result` (secciones 9–10) |

**Del código:**
- En `buscar_precio`, `.iter().find(...)` busca en una lista el primer elemento que cumple una condición ([lección 31](../31-consumidores-iterador-propio/README.md)).
- `impl Error for ErrorEdad` también define `source()`, que devuelve el error original que causó este (el `ParseIntError`). Sirve para mostrar la cadena completa de causas.
- El último test (`test_con_result`) devuelve `Result`, así que puede usar `?`: si falla, el test falla.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `cannot add ... to Result<...>` | Usar un `Result` como si fuera el valor | Sacarlo con `match`, `?`, `unwrap_or`... |
| `unused Result that must be used` (aviso) | Ignorar el resultado de algo que puede fallar | Tratarlo, o `let _ = ...` si de verdad no importa |
| `the ? operator can only be used in a function that returns Result or Option` | `?` en una función que devuelve otra cosa | Cambiar el tipo de retorno a `Result` |
| `? couldn't convert the error to ...` | El error no se puede convertir al tipo de la función | Implementar `From`, usar `map_err` o `Box<dyn Error>` |
| Panic `called Result::unwrap() on an Err value` | `unwrap()` sobre un error | Tratar el error |

## Cómo funciona Rust por dentro

**Los errores son valores.** Un `Result` es un enum normal: devolverlo cuesta lo mismo que devolver cualquier valor. No hay un mecanismo oculto que recorra la pila de llamadas buscando un `catch`, como en los lenguajes con excepciones. El flujo del error es visible en el código: cada `?` es un posible punto de salida.

**Qué hace `?` exactamente.** `valor?` equivale a `match valor { Ok(v) => v, Err(e) => return Err(From::from(e)) }`. Ese `From::from` es el que permite convertir automáticamente un error en otro (sección 9).

**Qué hace un panic.** Al hacer panic, Rust deshace la ejecución del hilo actual liberando todo lo que estaba en uso (los `drop` de la lección 16), muestra el mensaje y termina ese hilo. Si es el hilo principal, termina el programa. No está pensado para recuperarse de él.

**Por qué no excepciones.** Con excepciones, cualquier función puede lanzar cualquier error sin que su firma lo diga, y es fácil olvidarse de capturarlo. Con `Result`, el tipo dice si la función puede fallar y con qué error, y el compilador no deja ignorarlo.

## Resumen

- **Bugs** → `panic!` (detiene el programa). **Fallos esperados** → `Result` (se devuelven como valor).
- **`Result<T, E>`** es `Ok(valor)` o `Err(error)`; a diferencia de `Option`, el `Err` dice qué falló.
- Tratarlo: `match`, `if let`, `unwrap_or`, `is_err`; `unwrap`/`expect` solo si es seguro.
- **`?`**: si es `Err`, devuelve el error a quien llamó; si es `Ok`, saca el valor. Solo en funciones que devuelven `Result` u `Option`.
- `ok_or` convierte `Option` en `Result`; `map` y `map_err` transforman el valor o el error.
- Un **trait** es un contrato de métodos que un tipo puede cumplir (`impl Trait for Tipo`).
- **Error propio**: un enum + `Display` + `Error`; con **`From`**, `?` convierte los errores automáticamente.
- **`Box<dyn Error>`** acepta cualquier error; `main` puede devolver `Result`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Panic](../../glosario/21-errores/panic.md) · [Result](../../glosario/21-errores/result.md) · [Operador `?`](../../glosario/21-errores/operador.md) · [Trait `From`](../../glosario/21-errores/trait-from.md) · [Trait](../../glosario/21-errores/trait.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 20 · Colecciones: Vec, String, HashMap](../20-colecciones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [22 · Módulos y visibilidad →](../22-modulos/README.md)
<!-- /nav -->
