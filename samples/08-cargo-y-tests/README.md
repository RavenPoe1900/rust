# 08 · Cargo y tests

> Rust Book: capítulos 1.3 y 11.1 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p cargo-y-tests` · Tests: `cargo test -p cargo-y-tests`

<!-- nav -->
[← 07 · Macros y formato de texto](../07-macros-y-formato/README.md) · [Índice](../../README.md#hoja-de-ruta) · [09 · Variables, mut y const →](../09-variables/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es **compilar** y qué hace el compilador `rustc`;
- qué es **Cargo**, cómo es un proyecto y sus comandos principales;
- cómo funciona el **workspace** de este curso (`-p`) y cómo pasar datos al programa;
- qué es un **test**, cómo se escribe y cómo se ejecuta;
- qué pasa por dentro cuando ejecutas `cargo run`.

Conviene haber leído las lecciones [01](../01-hola-mundo/README.md) a [07](../07-macros-y-formato/README.md).

---

## Conceptos desde cero

### 1. Cargo: compilar, ejecutar y probar

#### Compilar

El ordenador no entiende Rust directamente: entiende **código máquina** (instrucciones binarias para el procesador). **Compilar** es traducir tu código Rust a un programa ejecutable. Lo hace el **compilador**, que se llama `rustc`.

Mientras traduce, el compilador **revisa** tu código: tipos, argumentos, formato... Por eso los errores que has visto en las lecciones anteriores aparecen **antes** de ejecutar el programa, no en mitad de su ejecución.

#### Cargo

**Cargo** es la herramienta que gestiona los proyectos de Rust: llama al compilador por ti, ejecuta el programa, pasa los tests y descarga librerías de otros. Si vienes de JavaScript, hace el trabajo de `npm`, `tsc` y `jest` juntos.

Un proyecto tiene esta forma:

```text
08-cargo-y-tests/
├── Cargo.toml      ← ficha del proyecto: nombre, versión, librerías que usa
└── src/
    └── main.rs     ← tu código; aquí está la función main
```

```toml
# Cargo.toml de esta lección
[package]
name = "cargo-y-tests"
version = "0.1.0"
edition = "2024"
```

#### Comandos

| Comando | Qué hace |
|---|---|
| `cargo run` | Compila y ejecuta el programa |
| `cargo build` | Solo compila (el programa queda en `target/debug/`) |
| `cargo check` | Solo revisa errores, sin generar el programa (más rápido) |
| `cargo test` | Ejecuta los tests |
| `cargo run --release` | Compila optimizado (más lento de compilar, programa mucho más rápido) |

**Por qué en este curso se escribe `-p cargo-y-tests`:** este repositorio contiene **muchos proyectos** (uno por lección) agrupados en un **workspace**. `-p` (de *package*) indica cuál quieres ejecutar:

```bash
cargo run -p cargo-y-tests
cargo test -p cargo-y-tests
```

**Pasar datos al programa:** lo que escribas después de `--` llega al programa como argumentos:

```bash
cargo run -p cargo-y-tests -- Ana
```

### 2. Tests

Un **test** es un trozo de código que **comprueba automáticamente** que otro trozo de código funciona. En lugar de ejecutar el programa y mirar a ojo si el resultado es correcto, escribes la comprobación una vez y Cargo la repite siempre que quieras.

```rust
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_dos_numeros() {
        assert_eq!(sumar(2, 3), 5);
        assert_eq!(sumar(-1, 1), 0);
    }
}
```

Qué significa cada pieza:

| Pieza | Significado |
|---|---|
| `#[test]` | "La función de abajo es un test". Lo que va entre `#[ ]` se llama **atributo**: una etiqueta que da instrucciones al compilador |
| `assert_eq!(a, b)` | Comprueba que `a` y `b` son iguales; si no, el test **falla** |
| `mod tests { ... }` | Agrupa los tests en una sección aparte (un **módulo**, [lección 22](../22-modulos/README.md)) |
| `#[cfg(test)]` | "Compila esta sección solo al ejecutar `cargo test`": los tests no van dentro del programa final |
| `use super::*;` | Permite que los tests usen las funciones del resto del archivo |

Al ejecutar `cargo test -p cargo-y-tests`:

```text
running 3 tests
test tests::pares_e_impares ... ok
test tests::suma ... ok
test tests::saluda ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

El orden de las líneas puede cambiar entre ejecuciones: Cargo ejecuta los tests **a la vez** (en paralelo), y cada uno escribe cuando termina.

Si una comprobación falla, Cargo muestra los dos valores para que veas la diferencia:

```text
assertion `left == right` failed
  left: 6
 right: 5
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p cargo-y-tests` y compara lo que sale con el código:

```text
── básico ──
2 + 3 = 5
Hola, Cargo!
── intermedio ──
¿4 es par? true
¿7 es par? false
── avanzado ──
Hola, desconocido!
compilado en modo debug (prueba con --release)
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `sumar()`, `saludo()`, `basico()` | Funciones pequeñas, pensadas para probarlas |
| 🟡 Intermedio | `es_par()`, `intermedio()` | Una función con varios casos que comprobar |
| 🔴 Avanzado | `avanzado()` | Leer argumentos de la terminal y saber si se compiló en debug o release |

**Prueba estos comandos** desde la carpeta raíz del curso y compara lo que sale:

```bash
cargo run -p cargo-y-tests              # saluda a "desconocido" y dice "modo debug"
cargo run -p cargo-y-tests -- Ana       # saluda a Ana
cargo run -p cargo-y-tests --release    # dice "modo release"
cargo test -p cargo-y-tests             # 3 tests
cargo test -p cargo-y-tests suma        # solo los tests cuyo nombre contiene "suma"
```

**La línea avanzada.** `avanzado()` usa cosas de lecciones posteriores:

```rust
let args: Vec<String> = std::env::args().skip(1).collect();
let quien = args.first().map(String::as_str).unwrap_or("desconocido");
```

En palabras: "toma los argumentos que se pasaron después de `--`, sáltate el primero (que es el nombre del programa), guárdalos en una lista; luego coge el primero y, si no hay ninguno, usa `\"desconocido\"`". Cada pieza (`Vec`, `collect`, `unwrap_or`) se explica en las lecciones [19](../19-enums/README.md), [20](../20-colecciones/README.md) y [31](../31-consumidores-iterador-propio/README.md); no hace falta entenderla todavía. `cfg!(debug_assertions)` vale `true` al compilar en modo debug.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `error: package(s) 'x' not found in workspace` | Nombre de paquete mal escrito en `-p` | Usar el `name` de su `Cargo.toml` (en este curso, la carpeta sin el número) |
| `assertion 'left == right' failed` | Un test encontró un valor distinto del esperado | Mirar `left` (lo obtenido) y `right` (lo esperado) |

## Cómo funciona Rust por dentro

Esto es lo que pasa cuando ejecutas `cargo run`:

1. **Expansión de macros.** El compilador sustituye cada macro por el código que genera. `println!("{} {}", a, b)` se convierte en código normal que escribe cada valor en pantalla.
2. **Comprobaciones.** Revisa que los tipos encajen (que `sumar` reciba números, que `doble` devuelva un `i32`...) y otras reglas de seguridad que verás desde la [lección 16](../16-ownership/README.md).
3. **Traducción a código máquina.** Genera el programa ejecutable, optimizado para tu procesador.
4. **Ejecución.** Cargo lanza el programa, que empieza por `main`.

Por eso la primera compilación tarda unos segundos y después el programa arranca al instante: todo el trabajo se ha hecho antes.

**Debug y release.** `cargo run` compila en modo **debug**: compila rápido y añade comprobaciones extra que ayudan a encontrar errores, pero el programa es más lento. `cargo run --release` optimiza el programa: tarda más en compilar, pero puede ejecutarse de 10 a 100 veces más rápido. Usa debug mientras desarrollas y release para medir el rendimiento o publicar.

## Resumen

- **Compilar** es traducir Rust a código máquina; el compilador revisa el código antes de que se ejecute.
- **Cargo** compila (`build`), revisa (`check`), ejecuta (`run`) y prueba (`test`); en este curso, `-p` elige la lección.
- Lo que va después de `--` llega al programa como argumentos.
- Un **test** es una función con `#[test]` que comprueba resultados con `assert_eq!` o `assert!`; vive en un módulo `#[cfg(test)]`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Atributo](../../glosario/08-cargo-y-tests/atributo.md) · [Binario](../../glosario/08-cargo-y-tests/binario.md) · [Cargo](../../glosario/08-cargo-y-tests/cargo.md) · [Compilador (rustc)](../../glosario/08-cargo-y-tests/compilador-rustc.md) · [Compilar](../../glosario/08-cargo-y-tests/compilar.md) · [Crate](../../glosario/08-cargo-y-tests/crate.md) · [Debug / Release](../../glosario/08-cargo-y-tests/debug-release.md) · [Paquete](../../glosario/08-cargo-y-tests/paquete.md) · [Workspace](../../glosario/08-cargo-y-tests/workspace.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 07 · Macros y formato de texto](../07-macros-y-formato/README.md) · [Índice](../../README.md#hoja-de-ruta) · [09 · Variables, mut y const →](../09-variables/README.md)
<!-- /nav -->
