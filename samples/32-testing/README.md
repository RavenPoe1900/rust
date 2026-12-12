# 32 · Testing

> Rust Book: capítulo 11 · Código de la lección: [src/lib.rs](src/lib.rs) y [tests/integracion.rs](tests/integracion.rs)
> Tests: `cargo test -p testing` · Tests ignorados: `cargo test -p testing -- --ignored`

<!-- nav -->
[← 31 · Consumidores, más adaptadores e iterador propio](../31-consumidores-iterador-propio/README.md) · [Índice](../../README.md#hoja-de-ruta) · [33 · Programas de terminal (CLI) con clap →](../33-cli/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **test** y por qué Rust no necesita instalar nada para tenerlos;
- las macros **`assert!`**, **`assert_eq!`** y **`assert_ne!`**, y cómo leer un test que falla;
- dónde se escriben los tests (`#[cfg(test)] mod tests`) y qué probar en cada función;
- tests que esperan un **panic** y tests que devuelven **`Result`**;
- cómo ejecutar solo algunos tests, ver sus `println!` e ignorar los lentos;
- qué es una **librería** (`lib.rs`) y los **tests de integración** (carpeta `tests/`);
- los **doc tests**: ejemplos de la documentación que se ejecutan;
- cómo sustituir una dependencia por una falsa (*mock*) usando un trait.

Conviene haber leído las lecciones [08](../08-cargo-y-tests/README.md) (sección "qué es un test"), [21](../21-errores/README.md) (`Result`, `?`), [22](../22-modulos/README.md) (módulos y privacidad) y [25](../25-traits/README.md) (traits).

---

## Conceptos desde cero

### 1. Qué es un test y para qué sirve

Un **test** es un trozo de código que **comprueba automáticamente** que otro trozo de código hace lo que debe. En vez de ejecutar el programa y mirar a ojo si el resultado es correcto, escribes la comprobación una vez y la repites siempre que quieras con un comando.

**Para qué sirve:**
- **Detectar errores pronto**: si cambias algo y rompes otra cosa sin darte cuenta, el test lo avisa.
- **Cambiar código sin miedo**: si todos los tests pasan después de un cambio, lo que comprueban sigue funcionando.
- **Documentar**: un test muestra con un ejemplo real cómo se usa una función y qué devuelve.

**Analogía:** es la lista de comprobación de un piloto antes de despegar. No confía en que "seguramente todo está bien": revisa cada punto, cada vez.

En JS necesitas instalar Jest o Vitest. **En Rust los tests vienen incluidos**: el compilador sabe ejecutarlos y Cargo tiene el comando `cargo test`.

### 2. Tu primer test

Un test es una **función normal con `#[test]` encima**. Ese `#[test]` es un **atributo**: una etiqueta que le dice al compilador "esta función es un test; ejecútala con `cargo test`".

```rust
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn suma_dos_positivos() {
    assert_eq!(sumar(2, 3), 5);
}
```

`assert_eq!(a, b)` comprueba que `a` y `b` son iguales. Si lo son, no pasa nada; si no, el test **falla**.

Se ejecutan todos con:

```bash
cargo test
```

```text
running 1 test
test tests::suma_dos_positivos ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Cómo leer el resultado:

| Palabra | Significa |
|---|---|
| `ok` | el test pasó |
| `FAILED` | el test falló |
| `passed` / `failed` | cuántos pasaron / fallaron |
| `ignored` | cuántos se saltaron a propósito (sección 8) |
| `filtered out` | cuántos no se ejecutaron porque pediste solo algunos (sección 8) |

**Cómo decide Rust que un test falla:** un test falla si hace **panic** (lección 21). Eso es lo que hacen las macros `assert!` cuando la comprobación no se cumple. Si la función termina sin panic, el test pasa.

### 3. Las tres macros de comprobación

| Macro | Comprueba | Ejemplo |
|---|---|---|
| `assert!(condición)` | que la condición es `true` | `assert!(es_par(4));` |
| `assert_eq!(a, b)` | que `a == b` | `assert_eq!(sumar(2, 3), 5);` |
| `assert_ne!(a, b)` | que `a != b` | `assert_ne!(sumar(1, 1), 3);` |

```rust
pub fn es_par(n: i32) -> bool {
    n % 2 == 0
}

#[test]
fn pares_e_impares() {
    assert!(es_par(4));
    assert!(!es_par(7));          // ! = "no": comprueba que 7 NO es par
    assert_ne!(sumar(1, 1), 3);
}
```

Un test puede tener varias comprobaciones: falla en cuanto **una** no se cumple.

**Cuando un test falla**, `cargo test` dice qué test, en qué línea y por qué:

```rust
#[test]
fn falla_assert_eq() {
    assert_eq!(sumar(2, 2), 5);
}
```

```text
running 1 test
test falla_assert_eq ... FAILED

failures:

---- falla_assert_eq stdout ----
thread 'falla_assert_eq' panicked at tests/fallos.rs:5:5:
assertion `left == right` failed
  left: 4
 right: 5

failures:
    falla_assert_eq

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`left` es lo primero que pusiste en `assert_eq!` (lo que devolvió tu código: 4) y `right` lo segundo (lo que esperabas: 5). La costumbre es poner **primero el resultado real y después el esperado**.

**Mensaje propio.** `assert!` solo dice "falló". Puedes añadir un mensaje, con `{}` como en `println!`, para saber qué pasó:

```rust
#[test]
fn falla_assert_con_mensaje() {
    let n = 7;
    assert!(es_par(n), "esperaba que {n} fuera par");
}
```

```text
---- falla_assert_con_mensaje stdout ----
thread 'falla_assert_con_mensaje' panicked at tests/fallos.rs:11:5:
esperaba que 7 fuera par
```

### 4. Dónde se escriben: `#[cfg(test)] mod tests`

La costumbre en Rust es poner los tests **en el mismo archivo** que el código que prueban, al final, dentro de un módulo llamado `tests`:

```rust
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_dos_positivos() {
        assert_eq!(sumar(2, 3), 5);
    }
}
```

Línea por línea:

- **`mod tests { ... }`**: un módulo (lección 22) para tener los tests separados del código normal.
- **`#[cfg(test)]`**: "compila este módulo **solo** cuando se ejecuten los tests". Con `cargo build` o `cargo run` el módulo no existe, así que los tests no hacen más grande tu programa.
- **`use super::*;`**: "trae todo lo del módulo padre". Sin esta línea, dentro de `tests` habría que escribir `super::sumar(2, 3)`.

**Los tests pueden probar funciones privadas.** Como `tests` es un módulo **hijo**, ve lo privado del padre (lección 22, sección 4):

```rust
fn normalizar(s: &str) -> String {      // sin pub: privada
    s.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_texto() {
        assert_eq!(normalizar("  HoLa "), "hola");
    }
}
```

Estos tests, junto al código y con acceso a todo, se llaman **tests unitarios**: prueban cada pieza (unidad) por separado.

### 5. Qué probar

Un buen conjunto de tests para una función cubre tres tipos de caso:

1. **El caso normal**: el uso típico.
2. **Los bordes**: cero, negativos, texto vacío, lista vacía, el máximo... donde suelen esconderse los bugs.
3. **Los errores**: lo que debería fallar, falla como debe.

```rust
#[test]
fn suma_dos_positivos() {
    assert_eq!(sumar(2, 3), 5);
}

#[test]
fn suma_con_negativos() {
    assert_eq!(sumar(-2, -3), -5);
    assert_eq!(sumar(-2, 2), 0);
}
```

**Pon nombres que digan qué se prueba.** `suma_con_negativos` dice mucho más que `test2` cuando falla.

Muchos tests siguen el esquema **preparar → ejecutar → comprobar** (en inglés *Arrange, Act, Assert*):

```rust
#[test]
fn edad_valida() -> Result<(), String> {
    let texto = " 30 ";             // preparar
    let e = edad(texto)?;           // ejecutar
    assert_eq!(e, 30);              // comprobar
    Ok(())
}
```

### 6. Tests que esperan un panic: `#[should_panic]`

A veces lo correcto es que una función **haga panic**, por ejemplo al dividir entre cero. Para comprobarlo se añade `#[should_panic]`: el test **pasa si hay panic** y falla si no lo hay.

```rust
pub fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("división por cero");
    }
    a / b
}

#[test]
#[should_panic(expected = "división por cero")]
fn dividir_entre_cero() {
    dividir(10, 0);
}
```

```text
test tests::dividir_entre_cero - should panic ... ok
```

`expected = "..."` exige además que el mensaje del panic contenga ese texto. Así el test no pasa por accidente si la función hace panic por otro motivo.

Si la función no hace panic, el test falla:

```text
---- no_hace_panic stdout ----
note: test did not panic as expected at tests/fallos.rs:16:4
```

### 7. Tests que devuelven `Result`

Un test también puede devolver `Result<(), E>`. Así puedes usar `?` dentro (lección 21): si algo devuelve `Err`, el test termina y falla mostrando el error.

```rust
pub fn edad(texto: &str) -> Result<u32, String> {
    texto.trim().parse::<u32>().map_err(|_| format!("'{texto}' no es una edad"))
}

#[test]
fn edad_valida() -> Result<(), String> {
    let e = edad(" 30 ")?;     // si fuera Err, el test fallaría aquí
    assert_eq!(e, 30);
    Ok(())                     // llegar al final = pasar
}
```

Si devuelve `Err`, verás el error:

```text
---- devuelve_err stdout ----
Error: "'abc' no es una edad"
```

**Para comprobar que algo falla**, no hace falta devolver `Result`: basta con `is_err()`:

```rust
#[test]
fn edad_invalida() {
    assert!(edad("treinta").is_err());
}
```

### 8. Ejecutar solo algunos tests, ver los `println!` e ignorar los lentos

**Filtrar por nombre.** Lo que escribas después de `cargo test` ejecuta solo los tests cuyo nombre **contiene** ese texto:

```bash
cargo test edad
```

```text
running 2 tests
..
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
```

Se ejecutaron `edad_valida` y `edad_invalida`; los otros 6 quedaron fuera (`filtered out`). En este curso, como hay muchos paquetes, se añade `-p`: `cargo test -p testing email`.

**Ver los `println!`.** Por defecto, `cargo test` **oculta** lo que imprimen los tests que pasan, para que la salida quede limpia. Para verlo:

```bash
cargo test -- --nocapture
```

```text
running 1 test
calculando...
.
```

El `--` separa las opciones de Cargo de las opciones del ejecutor de tests. `--nocapture` es de las segundas.

**Ignorar tests lentos.** `#[ignore]` hace que un test se salte salvo que lo pidas:

```rust
#[test]
#[ignore]
fn muy_lento() {
    // ...
}
```

```text
test tests::muy_lento ... ignored
```

Para ejecutar solo los ignorados: `cargo test -- --ignored`.

**Los tests se ejecutan a la vez** (en paralelo, cada uno en su propio hilo), para terminar antes. Por eso un test no debe depender de lo que haga otro: el orden no está garantizado.

### 9. Librería y binario

Hasta ahora todas las lecciones eran **binarios**: un `src/main.rs` con una función `main` que se ejecuta. Esta lección es una **librería**: un `src/lib.rs` **sin** `main`, con funciones pensadas para que las use otro código.

| | Binario | Librería |
|---|---|---|
| Archivo | `src/main.rs` | `src/lib.rs` |
| Tiene `main` | sí | no |
| Se ejecuta con | `cargo run` | no se ejecuta sola; se usa desde otro crate |
| Se crea con | `cargo new nombre` | `cargo new --lib nombre` |

Por eso esta lección no tiene `cargo run`: solo `cargo test`. Y es una librería porque los tests de integración (sección siguiente) necesitan una.

Un proyecto puede tener los dos a la vez: la lógica en `lib.rs` y un `main.rs` pequeño que la usa. Es lo habitual en proyectos reales, porque así toda la lógica se puede probar.

### 10. Tests de integración: la carpeta `tests/`

Los tests unitarios (sección 4) prueban cada pieza desde dentro. Los **tests de integración** prueban la librería **desde fuera**, como la usaría otra persona.

Van en una carpeta **`tests/`**, al lado de `src/`:

```text
calc/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    └── api.rs        ← test de integración
```

```rust
// tests/api.rs
use calc::sumar;      // se importa la librería por su nombre, como una dependencia

#[test]
fn suma_desde_fuera() {
    assert_eq!(sumar(40, 2), 42);
}
```

Diferencias con los unitarios:

- **No hace falta `#[cfg(test)]` ni `mod tests`**: Cargo sabe que todo lo que hay en `tests/` son tests.
- **Cada archivo de `tests/` es un crate aparte.** Por eso se importa con el nombre de la librería (`use calc::sumar`), no con `super`.
- **Solo ven lo `pub`.** Si intentas usar una función privada:

```text
error[E0603]: function `normalizar` is private
 --> tests/privada.rs:2:16
  |
2 | fn t() { calc::normalizar("x"); }
  |                ^^^^^^^^^^ private function
```

Esto es justo lo que se quiere: comprobar que la parte **pública** funciona, sin depender de cómo está hecha por dentro.

Al ejecutar `cargo test` verás un bloque de resultados para cada tipo: los unitarios, cada archivo de `tests/` y los doc tests.

### 11. Doc tests: documentación que se prueba

Los comentarios con **tres barras `///`** son **documentación**: describen la función que viene debajo y salen en la página de documentación que genera `cargo doc`. Si dentro pones un bloque de código entre ```` ``` ````, **Rust lo ejecuta como un test**:

````rust
/// Suma dos números.
///
/// ```
/// assert_eq!(calc::sumar(2, 2), 4);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}
````

```text
running 1 test
test src/lib.rs - sumar (line 3) ... ok
```

**Para qué sirve:** los ejemplos de la documentación suelen quedarse anticuados cuando el código cambia. Con los doc tests, si el ejemplo deja de funcionar, `cargo test` falla:

```text
---- src/lib.rs - sumar (line 3) stdout ----
Test executable failed (exit status: 101).
stderr:
assertion `left == right` failed
  left: 4
 right: 5
```

El ejemplo se compila **como si fuera código de fuera** de la librería: por eso hay que escribir `calc::sumar` (o un `use`), y solo puede usar lo `pub`.

Toda la documentación de la librería estándar y de los crates de [docs.rs](https://docs.rs) está hecha así: sus ejemplos están probados.

### 12. Probar sin efectos reales: dependencias falsas con traits

Algunas funciones dependen de cosas que cambian o que no quieres usar en un test: la hora actual, una base de datos, enviar un email... ¿Cómo pruebas un saludo que depende de la hora, si la hora cambia cada vez?

La solución es **no depender de la cosa real, sino de un trait** (lección 25). En el test pasas una versión falsa que devuelve lo que tú quieras:

```rust
pub trait Reloj {
    fn hora(&self) -> u32;
}

pub fn saludo_segun_hora(reloj: &impl Reloj) -> &'static str {
    match reloj.hora() {
        5..=11 => "buenos días",
        12..=19 => "buenas tardes",
        _ => "buenas noches",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct RelojFijo(u32);            // reloj falso: siempre da la hora que le digas

    impl Reloj for RelojFijo {
        fn hora(&self) -> u32 {
            self.0
        }
    }

    #[test]
    fn saludo_con_reloj_falso() {
        assert_eq!(saludo_segun_hora(&RelojFijo(8)), "buenos días");
        assert_eq!(saludo_segun_hora(&RelojFijo(15)), "buenas tardes");
        assert_eq!(saludo_segun_hora(&RelojFijo(23)), "buenas noches");
    }
}
```

En el programa real pasarías un `RelojDelSistema` que lee la hora de verdad. En el test, un `RelojFijo` controlado. `saludo_segun_hora` no nota la diferencia: solo pide "algo que cumpla `Reloj`".

A la versión falsa se le llama **mock** (o *fake*). En Jest usarías `jest.mock()`, que cambia módulos mientras el programa corre; en Rust se hace con un trait, de forma explícita y comprobada por el compilador. Es la misma idea que la inyección de dependencias de NestJS.

---

## Qué hay en el código

[src/lib.rs](src/lib.rs) es una librería (no tiene `main`) y [tests/integracion.rs](tests/integracion.rs) es su test de integración. Ejecútalos con `cargo test -p testing`:

```text
running 7 tests
...i...
test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 2 tests
..
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 3 tests
...
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Los tres bloques son: los tests unitarios de `lib.rs` (la `i` es el test ignorado), los de integración y los doc tests. Con `-q` (*quiet*) cada test pasado se muestra como un punto; sin él, se muestra su nombre.

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `sumar`, `suma_basica` | `assert!`, `assert_eq!`, `assert_ne!`, mensaje propio y un doc test (secciones 2–3 y 11) |
| 🟡 Intermedio | `dividir`, `validar_email`, `email_valido`, `emails_invalidos` | `#[should_panic]`, test que devuelve `Result`, doc test con `should_panic` (secciones 6–7) |
| 🔴 Avanzado | `Reloj`, `RelojFijo`, `normalizar`, `test_lento`, [tests/integracion.rs](tests/integracion.rs) | Mock con trait, probar una función privada, `#[ignore]`, test de integración (secciones 4, 8, 10 y 12) |

**Del código, lo que no se ha explicado arriba:**
- En `dividir`, el doc test empieza con ```` ```should_panic ````: es la versión para doc tests de `#[should_panic]`.
- `# Panics` dentro de la documentación es una sección con título: la convención es documentar cuándo una función puede hacer panic.
- `validar_email` usa `split_once('@')`, que parte el texto en dos por la primera `@` y devuelve `Option<(antes, después)>`. `.ok_or("falta @")?` convierte el `None` en un error y lo devuelve (lección 21).
- `emails_invalidos` recorre varios casos con un `for` y usa el mensaje del `assert!` para saber cuál falló: `"debería fallar: {malo:?}"`.
- `#[ignore = "lento, ejecutar a mano"]` añade el motivo, que aparece al listar los tests.
- `std::thread::sleep(...)` detiene el hilo durante un tiempo; simula un test lento.

## Si vienes de JS/NestJS

| Jest | Rust |
|---|---|
| instalar `jest` | ya viene incluido |
| `test('suma', () => { ... })` | `#[test] fn suma() { ... }` |
| `expect(x).toBe(5)` | `assert_eq!(x, 5)` |
| `expect(x).not.toBe(5)` | `assert_ne!(x, 5)` |
| `expect(x).toBeTruthy()` | `assert!(x)` |
| `expect(() => f()).toThrow('msg')` | `#[should_panic(expected = "msg")]` |
| `test.skip` | `#[ignore]` |
| `jest -t "email"` | `cargo test email` |
| archivos `*.spec.ts` aparte | `mod tests` en el mismo archivo, o carpeta `tests/` |
| `jest.mock('./reloj')` | un trait y un struct falso que lo implementa |

## Errores comunes

| Problema | Causa | Solución |
|---|---|---|
| `cannot find function ... in this scope` dentro de `mod tests` | Falta traer las funciones del padre | `use super::*;` |
| `E0603: function ... is private` en `tests/` | Los tests de integración solo ven lo `pub` | Probarla con un test unitario, o hacerla `pub` si debe ser pública |
| `test did not panic as expected` | `#[should_panic]` pero la función no hizo panic | Revisar la función o el test |
| `panic did not contain expected string` | El panic tiene otro mensaje distinto a `expected` | Corregir el texto de `expected` |
| Los `println!` de un test no salen | `cargo test` los oculta si el test pasa | `cargo test -- --nocapture` |
| Un doc test no compila con `cannot find function` | El ejemplo se compila desde fuera de la librería | Escribir `nombre_crate::funcion` o añadir un `use` |
| Tests que fallan "a veces" | Comparten algo (un archivo, una variable global) y se ejecutan a la vez | Hacerlos independientes, o `cargo test -- --test-threads=1` |

## Cómo funciona Rust por dentro

**`cargo test` compila un programa distinto.** Compila tu código con los `#[cfg(test)]` activados y le añade un `main` generado que llama a cada función `#[test]`. Cada test se ejecuta en su propio hilo; si ese hilo hace panic, el test se marca como fallido y los demás siguen.

**Tres compilaciones.** Los tests unitarios se compilan **dentro** de tu crate (por eso ven lo privado). Cada archivo de `tests/` se compila como un crate **aparte** que usa tu librería como dependencia. Y `rustdoc` extrae cada bloque de los `///`, lo envuelve en un `main` y lo compila también como código de fuera.

**`#[cfg(test)]` es compilación condicional.** `cfg` significa "configuración": el código marcado solo existe cuando esa configuración está activa. En `cargo build` el módulo `tests` se elimina antes de compilar, como si no estuviera escrito.

## Resumen

- Un **test** es una función con **`#[test]`**; se ejecutan todos con **`cargo test`**. Falla si hace **panic**.
- **`assert!`**, **`assert_eq!`** (real, esperado) y **`assert_ne!`**; se les puede añadir un mensaje.
- Tests **unitarios** en `#[cfg(test)] mod tests` con `use super::*;`, en el mismo archivo. Ven lo privado.
- Prueba el caso normal, los **bordes** y los **errores**, con nombres que digan qué se comprueba.
- **`#[should_panic(expected = "...")]`** para lo que debe hacer panic; devolver **`Result`** para usar `?`.
- `cargo test nombre` filtra; `-- --nocapture` muestra los `println!`; **`#[ignore]`** salta los lentos.
- **Librería** = `src/lib.rs`, sin `main`. Los **tests de integración** (`tests/`) la usan desde fuera y solo ven lo `pub`.
- **Doc tests**: los ejemplos dentro de `///` se ejecutan como tests.
- Para probar sin efectos reales, depende de un **trait** y pasa una implementación falsa (**mock**).

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Test unitario](../../glosario/32-testing/test-unitario.md) · [Test de integración](../../glosario/32-testing/test-de-integracion.md) · [Doc test](../../glosario/32-testing/doc-test.md) · [`assert!` / `assert_eq!`](../../glosario/32-testing/assert-assert-eq.md) · [`#[should_panic]`](../../glosario/32-testing/should-panic.md) · [Librería](../../glosario/32-testing/libreria.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 31 · Consumidores, más adaptadores e iterador propio](../31-consumidores-iterador-propio/README.md) · [Índice](../../README.md#hoja-de-ruta) · [33 · Programas de terminal (CLI) con clap →](../33-cli/README.md)
<!-- /nav -->
