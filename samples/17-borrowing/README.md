# 17 · Referencias y borrowing

> Rust Book: 4.2–4.3 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p borrowing` · Tests: `cargo test -p borrowing`

<!-- nav -->
[← 16 · Ownership](../16-ownership/README.md) · [Índice](../../README.md#hoja-de-ruta) · [18 · Structs y métodos →](../18-structs/README.md)
<!-- /nav -->

## Qué vas a aprender

En la lección 16 viste que pasar un `String` a una función lo **mueve** y ya no puedes usarlo. Esta lección resuelve ese problema:

- qué es una **referencia** (`&`): una forma de **prestar** un valor sin entregarlo;
- cómo prestar **para leer** (`&`) y **para modificar** (`&mut`);
- la **regla de oro** de los préstamos y por qué existe;
- qué es el **borrow checker** y cómo leer sus errores;
- qué es un **slice**: una referencia a un **trozo** de una lista o de un texto;
- por qué en Rust no pueden existir **referencias colgantes**.

Antes conviene haber leído la [lección 16](../16-ownership/README.md) (dueño, move, `String` vs `&str`).

---

## Conceptos desde cero

### 1. El problema: mover es incómodo

Con lo que sabes hasta ahora, si una función necesita **leer** un texto, se queda con él:

```rust
fn longitud(s: String) -> usize {
    s.len()
}

let s = String::from("hola");
let n = longitud(s);   // s se mueve a la función
println!("{s}");       // ❌ error: s ya no es tuya
```

Para seguir usándolo tendrías que clonarlo (copia innecesaria) o hacer que la función te lo devuelva (incómodo). En la vida real, si un amigo quiere leer tu libro, **se lo prestas**: él lo lee y te lo devuelve, y el libro sigue siendo tuyo. Eso es una **referencia**.

### 2. Referencias: prestar sin entregar

Una **referencia** es una forma de acceder a un valor **sin ser su dueño**. Se crea poniendo `&` delante del valor, y el tipo se escribe con `&` delante: `&String`, `&str`, `&i32`.

```rust
fn longitud(s: &str) -> usize {   // recibe un PRÉSTAMO de texto
    s.len()
}

fn main() {
    let s = String::from("hola");
    let n = longitud(&s);         // presto s con &
    println!("'{s}' tiene {n} letras"); // ✅ s sigue siendo mía
}
```

```text
'hola' tiene 4 letras
```

Prestar se llama **borrowing** (tomar prestado). Mientras dura el préstamo, la función puede **leer** el valor, pero el dueño sigue siendo `main`. Cuando la función termina, el préstamo acaba y no se libera nada, porque la función no era la dueña.

Se puede prestar tantas veces como quieras:

```rust
fn saludar(nombre: &String) {
    println!("Hola, {nombre}");
}

fn main() {
    let s = String::from("Ana");
    saludar(&s);
    saludar(&s);
    println!("{s}"); // sigue aquí
}
```

```text
Hola, Ana
Hola, Ana
Ana
```

**Consejo:** en los parámetros de texto usa `&str` en lugar de `&String`. Así la función acepta tanto un `String` prestado (`&s`) como un texto escrito en el código (`"literal"`). Rust convierte `&String` en `&str` automáticamente.

```rust
println!("{}", longitud(&s));       // un String prestado
println!("{}", longitud("literal")); // un texto fijo
```

### 3. Referencias mutables: prestar para modificar

Una referencia normal (`&`) solo deja **leer**. Si intentas modificar a través de ella:

```rust
fn agregar(s: &String) {
    s.push('!');
}
```

```text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
  |
1 | fn agregar(s: &String) { s.push('!'); }
  |                          ^ `s` is a `&` reference, so it cannot be borrowed as mutable
help: consider changing this to be a mutable reference
  |
1 | fn agregar(s: &mut String) { s.push('!'); }
  |                +++
```

Para prestar **con permiso de modificar** se usa **`&mut`**, tanto en el tipo del parámetro como al llamar:

```rust
fn agregar_saludo(s: &mut String) {
    s.push_str(", mundo");
}

fn main() {
    let mut s = String::from("hola");   // la variable tiene que ser mut
    agregar_saludo(&mut s);             // presto con permiso de modificar
    println!("{s}");
}
```

```text
hola, mundo
```

Tres cosas tienen que ser `mut`: la **variable** (`let mut s`), el **préstamo** (`&mut s`) y el **tipo del parámetro** (`&mut String`). Si la variable no es `mut`, no puedes prestarla para modificar:

```rust
let s = String::from("hola");
let r = &mut s;
```

```text
error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable
help: consider changing this to be mutable
  |
1 |     let mut s = String::from("hola");
  |         +++
```

#### Modificar un número prestado: `*`

Con un número, para cambiar el valor al que apunta la referencia hay que escribir `*` delante. `*` significa "el valor al que apunta esta referencia" (se llama **desreferenciar**):

```rust
fn incrementar(n: &mut i32) {
    *n += 1; // suma 1 al número prestado, no a la referencia
}

fn main() {
    let mut contador = 5;
    incrementar(&mut contador);
    incrementar(&mut contador);
    println!("{contador}");
}
```

```text
7
```

Con `String` no hacía falta el `*` porque los métodos (`.push_str()`, `.len()`) lo aplican automáticamente. También funciona al leer:

```rust
let x = 10;
let r = &x;
println!("{} {}", *r + 1, r); // *r = el valor 10; r se imprime igual
```

```text
11 10
```

### 4. La regla de oro de los préstamos

En cada momento, para un mismo valor puedes tener **una** de estas dos cosas, **nunca las dos a la vez**:

- **muchas** referencias de lectura (`&`), **o**
- **una sola** referencia de escritura (`&mut`).

Piénsalo como un documento compartido: muchas personas pueden **leerlo** a la vez sin problema. Pero si alguien lo está **editando**, nadie más debería leerlo ni editarlo en ese momento, porque vería un estado a medias o los cambios se pisarían.

**Varias lecturas a la vez: permitido.**

```rust
let s = String::from("hola");
let r1 = &s;
let r2 = &s;
println!("{r1} / {r2}");
```

```text
hola / hola
```

**Leer y escribir a la vez: no permitido.**

```rust
let mut s = String::from("hola");
let a = &s;         // préstamo de lectura
let b = &mut s;     // préstamo de escritura mientras a sigue viva
b.push('!');
println!("{a}");    // a se usa aquí, después de b
```

```text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  |
3 |     let a = &s;
  |             -- immutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ mutable borrow occurs here
5 |     b.push('!');
6 |     println!("{a}");
  |                - immutable borrow later used here
```

**Dos escrituras a la vez: no permitido.**

```rust
let mut s = String::from("hola");
let a = &mut s;
let b = &mut s;
a.push('!');
```

```text
error[E0499]: cannot borrow `s` as mutable more than once at a time
```

#### Un préstamo dura hasta su último uso

Un préstamo no dura hasta el final del bloque, sino hasta la **última vez que se usa** la referencia. Por eso esto sí compila: `r1` y `r2` ya no se usan cuando se crea `r3`.

```rust
let mut s = String::from("hola");
let r1 = &s;
let r2 = &s;
println!("{r1} / {r2}");  // último uso de r1 y r2: aquí terminan sus préstamos
let r3 = &mut s;          // ✅ ya no hay lecturas activas
r3.push('!');
println!("{r3}");
```

```text
hola / hola
hola!
```

### 5. El borrow checker

El **borrow checker** ("revisor de préstamos") es la parte del compilador que comprueba la regla de oro **antes** de ejecutar el programa. Si algún préstamo la incumple, no compila.

Sus errores siempre siguen el mismo esquema, y leerlos es la habilidad más útil en Rust:

- `... borrow occurs here`: **dónde empieza** cada préstamo;
- `... later used here`: **dónde se vuelve a usar** el primer préstamo (es decir, hasta dónde sigue vivo);
- en medio está el conflicto.

La solución casi siempre es **reordenar**: terminar de usar un préstamo antes de empezar el siguiente.

#### Un caso real: modificar una lista mientras la miras

Este error parece un capricho del compilador, pero evita un bug real:

```rust
let mut v = vec![1, 2, 3];
let primero = &v[0];   // referencia al primer elemento
v.push(4);             // añadir un elemento
println!("{primero}");
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
  |
2 |     let primero = &v[0];
  |                    - immutable borrow occurs here
3 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
4 |     println!("{primero}");
  |               ------- immutable borrow later used here
```

¿Por qué? Una lista guarda sus elementos en el heap con un espacio reservado. Si al añadir uno no cabe, la lista **se muda** a un espacio más grande y libera el antiguo. `primero` seguiría apuntando al sitio viejo, a memoria ya liberada. En C este error compila y falla al ejecutar, a veces solo de vez en cuando. En Rust no compila.

### 6. Slices: una referencia a un trozo

Un **slice** ("rebanada") es una referencia a **una parte** de una lista o de un texto. No copia nada: apunta dentro del original. Se crea con un **rango** (lección 14) entre corchetes:

| Slice | Toma |
|---|---|
| `&lista[1..4]` | de la posición 1 a la 3 (sin la 4) |
| `&lista[..2]` | desde el principio hasta la 1 |
| `&lista[3..]` | desde la 3 hasta el final |
| `&lista[..]` | todo |

```rust
let numeros = [10, 20, 30, 40, 50];
println!("{:?}", &numeros[1..4]);
println!("{:?}", &numeros[..2]);
println!("{:?}", &numeros[3..]);
```

```text
[20, 30, 40]
[10, 20]
[40, 50]
```

El tipo de un slice de números es **`&[i32]`** ("trozo de una lista de `i32`", sin tamaño fijo). Una función que recibe `&[i32]` acepta arrays, listas (`Vec`) y trozos de cualquiera de ellos:

```rust
fn suma(nums: &[i32]) -> i32 {
    let mut total = 0;
    for n in nums {
        total += n;
    }
    total
}

fn main() {
    let numeros = [10, 20, 30, 40, 50];
    println!("{}", suma(&numeros[1..4])); // un trozo: 20 + 30 + 40
    let lista = vec![1, 2, 3];
    println!("{}", suma(&lista));         // una lista entera
}
```

```text
90
6
```

Un slice también puede ser **mutable** (`&mut [i32]`) para modificar los elementos:

```rust
fn duplicar_todos(nums: &mut [i32]) {
    for n in nums.iter_mut() { // iter_mut: recorre prestando cada elemento para modificarlo
        *n *= 2;
    }
}

let mut v = [1, 2, 3];
duplicar_todos(&mut v);
println!("{v:?}");
```

```text
[2, 4, 6]
```

#### `&str` es un slice de texto

Ahora se entiende el nombre: **`&str` es un slice de texto**, una referencia a un trozo de un texto:

```rust
let frase = String::from("hola mundo");
let hola: &str = &frase[0..4];
let mundo = &frase[5..];
println!("{hola}|{mundo}");
```

```text
hola|mundo
```

**Cuidado con los caracteres especiales.** Las posiciones de un texto se cuentan en **bytes**, no en caracteres. Las letras normales ocupan 1 byte, pero `ñ`, `á` o `¡` ocupan 2 y un emoji 4. Si cortas en mitad de un carácter, el programa se detiene:

```rust
let saludo = String::from("¡Hola!");
println!("{}", '¡'.len_utf8()); // cuántos bytes ocupa: 2
println!("{}", &saludo[2..]);   // desde el byte 2: correcto
let corte = saludo.len() - 6;   // 1: en mitad de '¡'
println!("{}", &saludo[0..corte]);
```

```text
2
Hola!
thread 'main' panicked at src/main.rs:5:27:
end byte index 1 is not a char boundary; it is inside '¡' (bytes 0..2 of string)
```

Cómo trabajar con caracteres de forma segura se ve en la [lección 20](../20-colecciones/README.md).

### 7. Referencias colgantes: imposibles en Rust

Una **referencia colgante** (*dangling reference*) apunta a un valor que **ya se liberó**. Es como guardar la dirección de una casa que ya han derribado. En C es un error frecuente y peligroso. En Rust, el compilador no deja que ocurra.

**Devolver una referencia a algo que se libera al salir de la función:**

```rust
fn colgante() -> &String {
    let s = String::from("x");
    &s // s se libera al terminar la función...
}
```

```text
error[E0106]: missing lifetime specifier
  |
1 | fn colgante() -> &String {
  |                  ^ expected named lifetime parameter
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: instead, you are more likely to want to return an owned value
  |
1 | fn colgante() -> String {
```

El compilador lo explica: "devuelves algo prestado, pero no hay de dónde tomarlo prestado". La solución es la que sugiere: **devolver el `String`** (entregar la propiedad), no una referencia.

**Usar una referencia después de que el valor desaparezca:**

```rust
let r;
{
    let x = 5;
    r = &x;
} // x se libera aquí
println!("{r}");
```

```text
error[E0597]: `x` does not live long enough
  |
3 |     let x = 5;
  |         - binding `x` declared here
4 |     r = &x;
  |         ^^ borrowed value does not live long enough
5 | }
  | - `x` dropped here while still borrowed
6 | println!("{r}");
  |           - borrow later used here
```

"`x` no vive lo suficiente": se libera en la línea 5, pero `r` la sigue usando en la 6. La herramienta que usa Rust para comprobar cuánto vive cada referencia se llama **lifetime**, y se estudia en la [lección 28](../28-lifetimes/README.md).

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p borrowing` y compara lo que sale con el código.

| Nivel | Funciones | Qué verás |
|---|---|---|
| 🟢 Básico | `longitud()`, `basico()` | Prestar con `&` sin perder el valor; `&str` acepta `String` y literales (sección 2) |
| 🟡 Intermedio | `agregar_saludo()`, `duplicar_todos()`, `intermedio()` | `&mut`, la regla de oro y préstamos que terminan en su último uso (secciones 3–4) |
| 🔴 Avanzado | `primera_palabra()`, `suma()`, `avanzado()` | Slices de texto y de listas; cortes de texto en bytes (sección 6) |

**Del código que se explica más adelante:** en `primera_palabra`, `s.as_bytes()` da el texto como lista de bytes y `b' '` es el byte del espacio; la función busca el primer espacio y devuelve el trozo anterior. En `suma`, `nums.iter().sum()` suma todos los elementos ([lección 31](../31-consumidores-iterador-propio/README.md)).

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `cannot borrow ... as mutable, as it is behind a & reference` | Modificar a través de `&` | Usar `&mut` en el parámetro y al llamar |
| `cannot borrow ... as mutable, as it is not declared as mutable` | Prestar con `&mut` una variable sin `mut` | `let mut` |
| `cannot borrow ... as mutable because it is also borrowed as immutable` (E0502) | Una lectura y una escritura a la vez | Terminar de usar la lectura antes de escribir |
| `cannot borrow ... as mutable more than once at a time` (E0499) | Dos escrituras a la vez | Usar una, terminarla, y luego la otra |
| `missing lifetime specifier` al devolver `&` | Devolver una referencia a algo local de la función | Devolver el valor (`String`), no una referencia |
| `does not live long enough` (E0597) | La referencia se usa después de liberar el valor | Hacer que el valor viva más (declararlo fuera del bloque) |
| Panic `is not a char boundary` | Cortar un texto en mitad de un carácter | Cortar en límites de carácter (lección 20) |

## Cómo funciona Rust por dentro

**Una referencia es una dirección con reglas.** `&T` guarda la dirección de memoria del valor, como un puntero en C. La diferencia es que el borrow checker demuestra al compilar que nunca apunta a memoria liberada y que nunca hay un préstamo de escritura a la vez que otro cualquiera. Al ejecutar no hay ninguna comprobación extra: el coste es cero.

**Por qué la regla "muchas `&` o una `&mut`".** Elimina dos tipos de errores: los de una sola tarea (modificar una lista mientras la recorres o la miras, como en la sección 5) y los de varias tareas a la vez (*data races*, lección 36). Es la misma regla para los dos casos.

**Un slice es dirección + longitud.** `&str` y `&[T]` guardan dónde empieza el trozo y cuántos elementos tiene (16 bytes en total). Por eso cortar (`&s[2..5]`) es instantáneo: no copia nada. Como `&str` garantiza que el texto es UTF-8 válido, cortar en mitad de un carácter hace panic.

**Conversión automática de `&String` a `&str`.** Si una función pide `&str` y le pasas `&String`, Rust la hace sola (se llama *deref coercion*). Pasa lo mismo con `&Vec<T>` → `&[T]`. Por eso los parámetros `&str` y `&[T]` son los más flexibles.

## Resumen

- Una **referencia** (`&valor`) **presta** un valor sin entregar la propiedad; el dueño sigue siendo el mismo.
- **`&`** presta para leer; **`&mut`** presta para modificar (la variable debe ser `mut`).
- **Regla de oro**: muchas `&` **o** una sola `&mut` a la vez, nunca las dos. Un préstamo dura hasta su último uso.
- El **borrow checker** comprueba la regla al compilar; sus errores indican dónde empieza cada préstamo y dónde se vuelve a usar.
- `*r` accede al valor al que apunta la referencia.
- Un **slice** (`&lista[1..3]`, `&texto[0..4]`) es una referencia a un trozo, sin copiar; `&str` y `&[T]` son slices.
- Rust no permite **referencias colgantes**: si un valor se libera, ninguna referencia puede seguir usándolo.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Referencia (`&`)](../../glosario/17-borrowing/referencia.md) · [Préstamo (borrowing)](../../glosario/17-borrowing/prestamo-borrowing.md) · [Borrow checker](../../glosario/17-borrowing/borrow-checker.md) · [Slice](../../glosario/17-borrowing/slice.md) · [Referencia colgante](../../glosario/17-borrowing/referencia-colgante.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 16 · Ownership](../16-ownership/README.md) · [Índice](../../README.md#hoja-de-ruta) · [18 · Structs y métodos →](../18-structs/README.md)
<!-- /nav -->
