# 07 · Macros y formato de texto

> Rust Book: capítulos 1.2 y 19.5 (macros), en versión simplificada · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p macros-y-formato` · Tests: `cargo test -p macros-y-formato`

<!-- nav -->
[← 06 · Más detalles sobre funciones](../06-mas-sobre-funciones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [08 · Cargo y tests →](../08-cargo-y-tests/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es una **macro**, por qué lleva `!` y por qué existen;
- a usar `println!`, `print!`, `format!`, `eprintln!`, `vec!`, `assert_eq!` y `dbg!`;
- en qué se diferencia una macro de una función;
- a dar formato al texto: decimales, alineación, ceros y `{:?}`.

Conviene haber leído la [lección 02](../02-funciones/README.md) (funciones).

---

## Conceptos desde cero

### 1. Macros

#### Qué es

Una **macro** es una herramienta que **escribe código por ti**. Tú escribes una línea corta y, **antes de compilar**, Rust la sustituye por el código completo que haría falta para hacer esa tarea.

Se reconocen porque su nombre **termina en `!`**: `println!`, `format!`, `vec!`.

Piensa en una macro como en un **atajo de teclado o una plantilla**: escribes poco y obtienes mucho, y la sustitución ocurre antes de que el programa exista.

#### Por qué existen

En la [lección 02](../02-funciones/README.md) viste que una función recibe **siempre el mismo número de argumentos, con tipos fijos**. Pero para imprimir en pantalla necesitas algo más flexible:

```rust
println!("Hola");                            // 1 argumento
println!("Hola, {}", "Ana");                 // 2 argumentos
println!("{} + {} = {}", 2, 3, 2 + 3);       // 4 argumentos, de tipos distintos
```

Con una función eso es imposible. Con una macro, sí: Rust mira cuántos `{}` hay, cuántos valores pasas, y genera el código exacto para ese caso.

#### Las macros que vas a usar en esta lección

**`println!`**: escribe texto en pantalla y salta de línea.

```rust
let edad = 30;
println!("Tengo {edad} años");             // la variable va dentro de { }
println!("{} + {} = {}", 2, 3, 2 + 3);     // o los valores en orden después del texto
```

```text
Tengo 30 años
2 + 3 = 5
```

**`print!`**: lo mismo, pero **sin** saltar de línea.

```rust
print!("sin ");
print!("salto");
println!(); // un println! vacío solo hace el salto de línea
```

```text
sin salto
```

**`format!`**: funciona igual que `println!`, pero en vez de imprimir **devuelve el texto** (un `String`) para que lo guardes en una variable.

```rust
let saludo = format!("Hola, {}", "Ana");
println!("{saludo}");
```

```text
Hola, Ana
```

**`eprintln!`**: imprime en la **salida de errores** (en inglés *stderr*). En la terminal se ve igual, pero los programas la tratan aparte: sirve para mensajes de error y de diagnóstico que no deben mezclarse con el resultado normal del programa.

```rust
eprintln!("Error: archivo no encontrado");
```

```text
Error: archivo no encontrado
```

**`vec!`**: crea una lista de valores (un `Vec`, que verás en la [lección 20](../20-colecciones/README.md)).

```rust
let numeros = vec![10, 20, 30];
println!("{:?}", numeros);
```

```text
[10, 20, 30]
```

**`assert_eq!`**: comprueba que dos valores son iguales y detiene el programa si no lo son. Se usa en los tests ([lección 08](../08-cargo-y-tests/README.md)).

```rust
assert_eq!(2 + 2, 4); // correcto: no pasa nada
```

**`dbg!`**: muestra un valor **para depurar** (buscar errores) y lo deja pasar, así que se puede poner en medio de un cálculo sin cambiarlo. Imprime el archivo y la línea, el código que se evaluó y su resultado:

```rust
fn doble(n: i32) -> i32 {
    n * 2
}

fn main() {
    let a = dbg!(doble(4));
    let b = dbg!(a + 1);
    println!("b = {b}");
}
```

```text
[src/main.rs:6:13] doble(4) = 8
[src/main.rs:7:13] a + 1 = 9
b = 9
```

Es más cómodo que un `println!` cuando buscas un fallo: no tienes que escribir el texto, te dice dónde está y no cambia el resultado (`a` sigue valiendo 8). Se escribe en la salida de errores, igual que `eprintln!`. Quítalo cuando termines de depurar.

**`panic!`** y **`todo!`**: detienen el programa con un mensaje. Se ven en la [lección 06](../06-mas-sobre-funciones/README.md).

#### Las macros comprueban tu código antes de ejecutarlo

Como la macro trabaja **al compilar**, detecta errores antes de que el programa se ejecute. Si pones dos `{}` pero solo un valor:

```rust
let x = 1;
println!("{} {}", x);
```

```text
error: 2 positional arguments in format string, but there is 1 argument
 --> src/main.rs:2:15
  |
2 |     println!("{} {}", x);
  |               ^^ ^^   -
```

Y si olvidas el `!`, Rust no sabe que es una macro y no entiende la línea:

```rust
println "hola";
```

```text
error: expected one of `!`, `.`, `::`, `;`, `?`, `{`, `}`, or an operator, found `"hola"`
```

Fíjate que el primer símbolo que el compilador esperaba es justamente `!`.

### 2. Macro vs función, lado a lado

Las dos cosas se **llaman** de forma parecida, pero son distintas:

| | Función | Macro |
|---|---|---|
| Cómo se reconoce | `nombre(...)` | `nombre!(...)` (con `!`) |
| Número de argumentos | Siempre el mismo | Puede variar |
| Tipos de los argumentos | Fijos, escritos en la definición | Pueden variar |
| Cuándo actúa | Cuando el programa **se ejecuta** | Cuando el programa **se compila** (genera código) |
| Cómo se crea | `fn nombre(...) { ... }` | `macro_rules!` (avanzado; no lo necesitas ahora) |
| Ejemplos | `main`, `sumar`, `saludo` | `println!`, `format!`, `vec!`, `assert_eq!` |

El mismo resultado, hecho de las dos formas:

```rust
// Con una FUNCIÓN escrita por ti: solo sirve para un nombre.
fn saludo(nombre: &str) -> String {
    format!("Hola, {nombre}!")
}

fn main() {
    let a = saludo("Ana");                            // función
    let b = format!("Hola, {}! Tienes {} años", "Luis", 30); // macro: tantos valores como quieras
    println!("{a}");
    println!("{b}");
}
```

```text
Hola, Ana!
Hola, Luis! Tienes 30 años
```

**Regla práctica:** tú vas a **escribir funciones** constantemente. Las macros, por ahora, solo las vas a **usar** (`println!`, `format!`, `vec!`...). Crear macros propias es un tema avanzado.

### 3. Dar formato al texto

Dentro del texto de `println!` y `format!`, las llaves `{ }` marcan dónde va un valor. Dentro de las llaves se pueden poner opciones de formato después de `:`:

| Código | Resultado | Qué hace |
|---|---|---|
| `println!("{n}")` con `n = 7` | `7` | Pone el valor de la variable |
| `println!("{}", n)` | `7` | Pone el siguiente valor de la lista |
| `println!("{pi:.2}")` con `pi = 3.14159` | `3.14` | 2 decimales |
| `println!("[{:>8}]", "der")` | `[     der]` | Alinea a la derecha en 8 espacios |
| `println!("[{:<8}]", "izq")` | `[izq     ]` | Alinea a la izquierda |
| `println!("[{:^8}]", "centro")` | `[ centro ]` | Centra |
| `println!("{:03}", 7)` | `007` | Rellena con ceros hasta 3 cifras |
| `println!("{:?}", "Ana")` | `"Ana"` | Formato **Debug**: muestra el valor como lo vería un programador (con comillas, con corchetes...) |

`{:?}` sirve para ver por dentro valores que no son texto simple, como listas o grupos de valores. `{:#?}` hace lo mismo, pero en varias líneas, más fácil de leer cuando el valor es grande:

```rust
println!("{:?}", (1, "dos"));
println!("{:#?}", (1, "dos"));
```

```text
(1, "dos")
(
    1,
    "dos",
)
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p macros-y-formato` y compara lo que sale con el código:

```text
── básico ──
Hola, Rust!
Hola, Rust!
2 + 3 = 5
sin salto
── intermedio ──
Teclado: 49.90 €
[10, 20, 30]
(esto va a la salida de errores)
[samples/07-macros-y-formato/src/main.rs:31:17] 21 * 2 = 42
doble = 42
── avanzado ──
[3.14]
[     der]
[izq     ]
[ centro ]
[007]
"Ana"
(
    1,
    "dos",
)
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | `println!` con variables y con valores, y `print!` sin salto de línea |
| 🟡 Intermedio | `etiqueta()`, `intermedio()` | `format!` para construir texto, `vec!`, `eprintln!` y `dbg!` |
| 🔴 Avanzado | `avanzado()` | Opciones de formato: `{:.2}`, `{:>8}`, `{:<8}`, `{:^8}`, `{:03}`, `{:?}` y `{:#?}` |

Al ejecutar verás la línea de `eprintln!` y la de `dbg!` mezcladas con el resto: en la terminal se ven igual, pero van a la salida de errores. Prueba `cargo run -p macros-y-formato 2>/dev/null` (en Linux o macOS) para ocultar la salida de errores y comprobarlo.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `2 positional arguments in format string, but there is 1 argument` | Más `{}` que valores en `println!`/`format!` | Igualar el número de `{}` y de valores |
| `expected one of '!' ...` | Olvidar el `!` de la macro | Escribir `println!`, no `println` |

## Resumen

- Una **macro** (`nombre!`) genera código al compilar; por eso acepta un número variable de valores y detecta errores antes de ejecutar.
- `println!` imprime, `format!` construye texto, `eprintln!` escribe errores, `vec!` crea listas y `dbg!` ayuda a depurar.
- Tú **escribes funciones**; las macros, por ahora, solo las **usas**.
- Dentro de `{ }` se puede dar formato después de `:` (`{:.2}`, `{:>8}`, `{:?}`...).

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Macro](../../glosario/07-macros-y-formato/macro.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 06 · Más detalles sobre funciones](../06-mas-sobre-funciones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [08 · Cargo y tests →](../08-cargo-y-tests/README.md)
<!-- /nav -->
