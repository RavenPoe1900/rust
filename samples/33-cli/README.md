# 33 · Programas de terminal (CLI) con clap

> Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p cli -- --help` · Tests: `cargo test -p cli`

<!-- nav -->
[← 32 · Testing](../32-testing/README.md) · [Índice](../../README.md#hoja-de-ruta) · [34 · JSON con serde →](../34-json/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un programa de **línea de comandos** (CLI) y las partes de un comando: **argumentos**, **opciones**, **flags** y **subcomandos**;
- cómo leer los argumentos a mano con `std::env::args()` y por qué se queda corto;
- qué es una **dependencia** y cómo se añade un crate externo al proyecto;
- cómo **clap** construye el programa entero (ayuda, validación, errores) a partir de un struct;
- cómo el **tipo** de cada campo decide las reglas: obligatorio, opcional, flag, número, repetible;
- valores cerrados con `ValueEnum` y **subcomandos** con un enum;
- cómo probar un CLI sin ejecutarlo.

Conviene haber leído las lecciones [08](../08-cargo-y-tests/README.md) (Cargo, la línea `std::env::args()`), [19](../19-enums/README.md) (enums y `match`), [24](../24-modulos-archivos-dependencias/README.md) (crates) y [27](../27-dyn-derive-traits-estandar/README.md) (`#[derive]`).

---

## Conceptos desde cero

### 1. Qué es un programa de línea de comandos

Un programa de **línea de comandos** o **CLI** (*Command Line Interface*) es un programa que se usa **escribiendo en la terminal**, sin ventanas ni botones. Ya usas muchos: `cargo`, `git`, `ls`, `npm`...

Le dices qué hacer con **palabras después de su nombre**:

```bash
git commit -m "arreglo"
cargo run -p cli
npm install --save-dev jest
```

En esta lección vas a construir uno propio, con su ayuda (`--help`), sus mensajes de error y varios comandos.

### 2. Las partes de un comando

Todas las palabras que escribes después del nombre del programa se llaman **argumentos**. Según su forma, tienen distintos nombres:

```text
cli  saludar  Ana  -n 2  --gritar
───  ───────  ───  ────  ────────
 │      │      │     │       └── flag: un interruptor; si está, está activado
 │      │      │     └────────── opción: un nombre y un valor (-n 2 o --veces 2)
 │      │      └──────────────── argumento posicional: se reconoce por su posición
 │      └─────────────────────── subcomando: qué acción hacer
 └────────────────────────────── el programa
```

| Parte | Forma | Ejemplo | Para qué |
|---|---|---|---|
| **Subcomando** | una palabra fija | `git commit`, `cargo run` | elegir la acción |
| **Argumento posicional** | un valor suelto | `Ana` | el dato principal; importa el orden |
| **Opción** | `--nombre valor` o `-n valor` | `--veces 2`, `-n 2` | un dato con nombre, en cualquier orden |
| **Flag** | `--nombre` o `-n`, sin valor | `--gritar`, `-v` | activar algo (sí/no) |

**Forma larga y corta.** Las opciones y flags suelen tener dos formas: la larga con dos guiones (`--veces`), fácil de leer, y la corta con uno (`-n`), rápida de escribir. Hacen lo mismo.

**El `--` de `cargo run`.** En este curso ejecutas el programa a través de Cargo. Para que Cargo sepa qué argumentos son suyos y cuáles de tu programa, se separan con `--`:

```bash
cargo run -p cli -- saludar Ana --gritar
#         ───────    ──────────────────
#         para Cargo  para tu programa
```

### 3. Leer los argumentos a mano: `std::env::args()`

Rust da los argumentos con `std::env::args()`, que devuelve un iterador (lección 30) de `String`:

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("{:?}", args);

    let nombre = args.get(1).map(|s| s.as_str()).unwrap_or("mundo");
    println!("Hola, {nombre}");
}
```

```bash
cargo run -- Ana --gritar 3
```

```text
["/home/raven/.cargo/target/debug/saludo", "Ana", "--gritar", "3"]
Hola, Ana
```

- La posición 0 es **la ruta del propio programa**. Tus argumentos empiezan en la 1.
- `args.get(1)` devuelve un `Option` (puede no haber argumento), y `unwrap_or("mundo")` da un valor por defecto (lección 19).

Funciona, pero **todo es texto suelto**. Para un programa real tendrías que escribir tú:

- distinguir `--gritar` de un nombre, y `-n 2` de `--veces 2`;
- convertir `"3"` en un número y avisar si alguien escribe `"tres"`;
- comprobar que no falta nada obligatorio;
- escribir un `--help` y mantenerlo al día cada vez que cambias algo;
- mostrar errores claros.

Es mucho trabajo repetitivo. Para eso existe **clap**.

### 4. Usar código de otros: dependencias

**clap** es un **crate** (lección 24) escrito por otras personas y publicado en [crates.io](https://crates.io), el almacén de crates de Rust. Es el equivalente de npm.

Para usar un crate de crates.io hay que añadirlo como **dependencia** en el `Cargo.toml` del proyecto:

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

- `version = "4"`: cualquier versión 4.x.
- `features = ["derive"]`: activa una parte opcional de clap, la que permite usar `#[derive(Parser)]`. Muchos crates dividen sus funciones en *features* para que solo compiles lo que usas.

También se puede hacer desde la terminal, que edita el `Cargo.toml` por ti:

```bash
cargo add clap --features derive
```

La primera vez que compilas, Cargo **descarga** el crate y lo compila junto con tu código. La versión exacta queda guardada en `Cargo.lock`, para que todo el mundo use la misma.

En este curso todas las lecciones comparten las versiones desde el `Cargo.toml` de la raíz, por eso el de esta lección dice `clap.workspace = true` ("usa la versión que diga el workspace").

### 5. Tu primer CLI con clap

Con clap **describes** los argumentos con un struct, y clap hace todo lo demás:

```rust
use clap::Parser;

/// Saluda a alguien
#[derive(Parser)]
struct Args {
    /// Nombre de la persona
    nombre: String,

    /// Cuántas veces saludar
    #[arg(short, long, default_value_t = 1)]
    veces: u8,

    /// Saludar en mayúsculas
    #[arg(long)]
    gritar: bool,

    /// Idioma del saludo (opcional)
    #[arg(short, long)]
    idioma: Option<String>,
}

fn main() {
    let args = Args::parse();       // lee, comprueba y convierte los argumentos

    let saludo = match args.idioma.as_deref() {
        Some("en") => "Hello",
        _ => "Hola",
    };
    for _ in 0..args.veces {
        let texto = format!("{saludo}, {}!", args.nombre);
        if args.gritar {
            println!("{}", texto.to_uppercase());
        } else {
            println!("{texto}");
        }
    }
}
```

```text
$ saludo Ana
Hola, Ana!

$ saludo Ana -v 3
Hola, Ana!
Hola, Ana!
Hola, Ana!

$ saludo Luis --gritar -i en
HELLO, LUIS!
```

Y la ayuda **la escribe clap**, sacando los textos de los comentarios `///`:

```text
$ saludo --help
Saluda a alguien

Usage: saludo [OPTIONS] <NOMBRE>

Arguments:
  <NOMBRE>  Nombre de la persona

Options:
  -v, --veces <VECES>    Cuántas veces saludar [default: 1]
      --gritar           Saludar en mayúsculas
  -i, --idioma <IDIOMA>  Idioma del saludo (opcional)
  -h, --help             Print help
```

Las piezas:

| Pieza | Qué hace |
|---|---|
| `#[derive(Parser)]` | Le pide a clap que genere el código que lee los argumentos y los guarda en este struct |
| `/// texto` | Comentario de documentación; clap lo usa como texto de ayuda |
| campo sin `#[arg]` (`nombre`) | argumento **posicional** |
| `#[arg(long)]` | opción o flag con forma larga: `--gritar` |
| `#[arg(short, long)]` | forma corta y larga; la corta es la primera letra: `-i`, `--idioma` |
| `default_value_t = 1` | valor si no se escribe la opción |
| `Args::parse()` | lee los argumentos reales; si hay un error, lo muestra y termina el programa |

Después de `parse()` tienes un struct normal: `args.nombre` es un `String` y `args.veces` un `u8`, ya convertidos y comprobados.

**`#[derive(Parser)]` es una macro especial.** En la lección 27 viste `#[derive(Debug)]`, que escribe código por ti. `Parser` funciona igual, pero la escribe clap: es un programa que **se ejecuta mientras se compila tu código**, lee tu struct (nombres, tipos, comentarios) y genera todo el código de lectura de argumentos y de la ayuda.

### 6. El tipo de cada campo decide la regla

clap mira **el tipo** de cada campo para saber cómo tratarlo:

| Tipo del campo | Cómo se comporta | Ejemplo en la terminal |
|---|---|---|
| `String` | obligatorio | `saludo Ana` |
| `Option<String>` | opcional: `None` si no se escribe | `-i en` o nada |
| `bool` | flag: `true` si aparece | `--gritar` |
| `u8`, `i32`, `f64`... | se convierte a número y se comprueba | `-v 3` |
| `Vec<String>` | se puede repetir | `-e casa -e urgente` |

Por eso no hay que escribir ninguna validación: si `veces` es `u8`, clap ya sabe que debe ser un número entero de 0 a 255.

### 7. Errores gratis

Como clap sabe las reglas, también **escribe los mensajes de error**. Tu código nunca recibe datos inválidos.

**Falta algo obligatorio:**

```text
$ saludo
error: the following required arguments were not provided:
  <NOMBRE>

Usage: saludo <NOMBRE>

For more information, try '--help'.
```

**El valor no es del tipo correcto:**

```text
$ saludo Ana -v dos
error: invalid value 'dos' for '--veces <VECES>': invalid digit found in string
```

**Fuera de rango** (en el código de la lección, `veces` es `u8`):

```text
$ cli saludar Ana -n 300
error: invalid value '300' for '--veces <VECES>': 300 is not in 0..=255
```

**Una opción que no existe:**

```text
$ cli saludar Ana --colores
error: unexpected argument '--colores' found
```

**Un subcomando mal escrito** (clap incluso sugiere el correcto):

```text
$ cli salud Ana
error: unrecognized subcommand 'salud'

  tip: a similar subcommand exists: 'saludar'
```

**Código de salida.** Al terminar, todo programa devuelve un número al sistema: **0 si fue bien**, otro número si falló. Los scripts lo usan para saber si un comando funcionó. Cuando clap encuentra un error de argumentos, termina con el código **2**.

### 8. Valores cerrados: `ValueEnum`

Cuando una opción solo admite unos valores concretos (una unidad de temperatura, una prioridad), se usa un **enum** con `#[derive(ValueEnum)]`:

```rust
#[derive(ValueEnum, Clone, Copy, Debug)]
enum Unidad {
    #[value(name = "c")]
    Celsius,
    #[value(name = "f")]
    Fahrenheit,
    #[value(name = "k")]
    Kelvin,
}

#[derive(Args, Debug)]
struct Convertir {
    valor: f64,
    #[arg(long, value_enum)]
    de: Unidad,
    #[arg(long, value_enum)]
    a: Unidad,
}
```

```text
$ cli convertir 100 --de c --a f
100 Celsius = 212.00 Fahrenheit
```

Si el usuario escribe otra cosa, clap le dice las opciones válidas:

```text
$ cli convertir 100 --de x --a f
error: invalid value 'x' for '--de <DE>'
  [possible values: c, f, k]
```

Y en tu código, `c.de` es un `Unidad`: puedes hacer un `match` sin preocuparte de textos mal escritos. `#[value(name = "c")]` cambia el texto que escribe el usuario; sin él, sería el nombre de la variante en minúsculas (`celsius`).

### 9. Subcomandos

Muchos programas hacen **varias cosas distintas**, cada una con sus propios argumentos: `git commit -m ...`, `git push origin`... Cada acción es un **subcomando**. En clap se describen con un **enum**, una variante por subcomando:

```rust
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Saluda a alguien
    Saludar(Saludar),        // los argumentos de saludar, en su propio struct
    /// Convierte temperaturas
    Convertir(Convertir),
}

fn main() {
    let cli = Cli::parse();
    match cli.comando {
        Comando::Saludar(args) => { /* ... */ }
        Comando::Convertir(args) => { /* ... */ }
    }
}
```

- `#[command(subcommand)]` dice "este campo es el subcomando".
- `#[derive(Subcommand)]` en el enum: cada variante es un subcomando, con su nombre en minúsculas (`saludar`, `convertir`).
- Los argumentos de cada uno van en un struct con `#[derive(Args)]`, o directamente dentro de la variante.
- Un `match` (lección 19) decide qué hacer. El compilador obliga a tratar todos los subcomandos.

Cada subcomando tiene su propia ayuda:

```text
$ cli saludar --help
Saluda a alguien

Usage: cli saludar [OPTIONS] <NOMBRE>

Arguments:
  <NOMBRE>  Nombre de la persona

Options:
  -n, --veces <VECES>  Cuántas veces saludar [default: 1]
  -v, --verbose        Muestra más información (flag global: vale en cualquier subcomando)
      --gritar         En mayúsculas
  -h, --help           Print help
```

### 10. Probar un CLI sin ejecutarlo

`Args::parse()` lee los argumentos reales de la terminal, que en un test no existen. Para los tests, clap tiene **`try_parse_from`**: recibe los argumentos como una lista y devuelve un `Result` en vez de terminar el programa:

```rust
#[test]
fn unidad_invalida() {
    let r = Cli::try_parse_from(["cli", "convertir", "1", "--de", "x", "--a", "c"]);
    assert!(r.is_err());
}

#[test]
fn saludar_dos_veces() {
    let c = Cli::try_parse_from(["cli", "saludar", "ana", "--veces", "2"]).unwrap();
    // ... comprobar lo que hace ejecutar(&c)
}
```

El primer elemento es el nombre del programa, como en `std::env::args()`.

**Separar la lógica de la terminal.** En el código de la lección, `main` solo lee los argumentos e imprime. Todo el trabajo lo hace `ejecutar(&cli)`, que **devuelve** las líneas en un `Vec<String>` en vez de imprimirlas. Así los tests pueden comprobar el resultado con `assert_eq!`.

---

## Qué hay en el código

[src/main.rs](src/main.rs) es un CLI con tres subcomandos, uno por nivel:

| Nivel | Comando | Qué verás |
|---|---|---|
| 🟢 Básico | `cargo run -p cli -- saludar Ana -n 2 --gritar` | Argumento posicional, opción con valor por defecto y flag (secciones 5–6) |
| 🟡 Intermedio | `cargo run -p cli -- convertir -40 --de c --a f` | `ValueEnum`, rango con `value_parser`, números negativos (secciones 7–8) |
| 🔴 Avanzado | `cargo run -p cli -- -v tareas agregar "aprender rust" -p alta -e casa -e urgente` | Subcomandos dentro de subcomandos, flag global, opción repetible, opciones incompatibles (sección 9) |

```text
$ cargo run -p cli -- --help
Herramienta de ejemplo de la lección 33.  ← este doc comment aparece en --help

Usage: cli [OPTIONS] <COMMAND>

Commands:
  saludar    Saluda a alguien
  convertir  Convierte temperaturas
  tareas     Gestiona tareas (subcomandos anidados)
  help       Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose  Muestra más información (flag global: vale en cualquier subcomando)
  -h, --help     Print help
  -V, --version  Print version

$ cargo run -p cli -- saludar Ana -n 2 --gritar
¡HOLA, ANA!
¡HOLA, ANA!

$ cargo run -p cli -- convertir -40 --de c --a f
-40 Celsius = -40.00 Fahrenheit

$ cargo run -p cli -- -v tareas agregar "aprender rust" -p alta -e casa -e urgente
[debug] Cli { verbose: true, comando: Tareas(Agregar { titulo: "aprender rust", prioridad: Alta, etiqueta: ["casa", "urgente"] }) }
✔ 'aprender rust' [Alta] etiquetas=["casa", "urgente"]
```

**Del código, lo que no se ha explicado arriba:**
- `#[command(name = "cli", version, about)]`: el nombre del programa, `--version` (sale del `Cargo.toml`: `cli 0.1.0`) y la descripción (sale del `///` del struct).
- `#[arg(short, long, global = true)] verbose`: una flag **global**, que vale en cualquier subcomando. Por eso aparece también en `cli saludar --help`.
- `#[arg(short = 'n', ...)] veces`: la letra corta se elige a mano, porque `-v` ya la usa `--verbose`. El test `estructura_valida` (con `Cli::command().debug_assert()`) detecta este tipo de choques.
- `#[arg(allow_negative_numbers = true)]`: sin esto, clap tomaría `-40` por una opción llamada `-4`.
- `value_parser = clap::value_parser!(u8).range(0..=6)`: limita `--decimales` a 0–6.

  ```text
  $ cli convertir 1 --de c --a f -d 9
  error: invalid value '9' for '--decimales <DECIMALES>': 9 is not in 0..=6
  ```
- `Tareas` es un subcomando con sus propios subcomandos (`tareas agregar`, `tareas listar`). Sus variantes llevan los campos directamente (`Agregar { titulo, prioridad, etiqueta }`) en vez de un struct aparte.
- `#[arg(long, conflicts_with = "todas")] pendientes`: no se puede usar junto con `--todas`:

  ```text
  $ cli tareas listar --pendientes --todas
  error: the argument '--pendientes' cannot be used with '--todas'
  ```
- `vec![texto; args.veces as usize]` crea un `Vec` con `texto` repetido; `as usize` convierte el `u8` al tipo que pide `vec!`.
- `{:.*}` en el `format!` usa el número de decimales que se le pasa como argumento (`c.decimales`).
- `std::iter::once("cli").chain(...)` en los tests pone `"cli"` delante de los argumentos (lección 31: `chain` une dos iteradores).

## Si vienes de JS/NestJS

| Node.js | Rust |
|---|---|
| `process.argv` | `std::env::args()` |
| `commander` / `yargs` | `clap` |
| `npm install commander` | `cargo add clap --features derive` |
| `package.json` → `dependencies` | `Cargo.toml` → `[dependencies]` |
| `package-lock.json` | `Cargo.lock` |
| `program.option('-n, --veces <n>')` | un campo `veces: u8` con `#[arg(short, long)]` |
| validar a mano que `veces` es un número | el tipo `u8` ya lo valida |
| `process.exit(2)` | lo hace `parse()` si hay un error |

## Errores comunes

| Problema | Causa | Solución |
|---|---|---|
| `cannot find derive macro Parser` | Falta la *feature* `derive` de clap | `clap = { version = "4", features = ["derive"] }` |
| Cargo dice `unexpected argument` con tus opciones | Falta el `--` en `cargo run` | `cargo run -p cli -- --gritar` |
| Al empezar el programa: `Short option names must be unique` | Dos campos con la misma letra corta | Elegir otra con `short = 'x'`; probarlo con `debug_assert()` en un test |
| Un número negativo se toma por una opción | `-40` empieza por guion | `#[arg(allow_negative_numbers = true)]` |
| `the trait ValueEnum is not implemented` | Usar `value_enum` con un enum sin el derive | `#[derive(ValueEnum, Clone)]` |
| El test se cierra sin mostrar el fallo | Usar `parse()` en un test | Usar `try_parse_from` |

## Cómo funciona Rust por dentro

**`#[derive(Parser)]` es una macro procedural.** Es un programa de Rust que el compilador **ejecuta mientras compila**: recibe el código de tu struct (nombres, tipos, atributos, comentarios `///`) y devuelve código nuevo, que se compila con el resto. Ese código nuevo contiene la lectura de argumentos, las conversiones, los mensajes de error y el texto de `--help`. Por eso la ayuda nunca se desfasa: se genera del mismo struct que usas.

**Validar antes de que llegue a tu código.** Todo se comprueba en `parse()`. Después tienes un struct con tipos concretos; no existe un `args["veces"]` que pueda ser `undefined` o un texto. Es la misma idea que el `ValidationPipe` de NestJS, resuelta con tipos.

**`std::env::args()` y textos raros.** Los argumentos llegan del sistema operativo, que no garantiza que sean UTF-8 válido. `args()` hace panic si no lo son; `args_os()` los da sin convertir. clap se ocupa de esto por ti.

## Resumen

- Una **CLI** es un programa que se usa desde la terminal. Sus partes: **subcomando**, **argumento posicional**, **opción** (`--veces 2`) y **flag** (`--gritar`).
- En `cargo run`, los argumentos de tu programa van después de **`--`**.
- `std::env::args()` da los argumentos como texto; la posición 0 es el propio programa.
- Una **dependencia** es un crate de otros, añadido en `[dependencies]` del `Cargo.toml` (o con `cargo add`).
- **clap** + `#[derive(Parser)]`: describes los argumentos con un struct y obtienes ayuda, validación y errores.
- El **tipo** decide la regla: `String` obligatorio, `Option` opcional, `bool` flag, `Vec` repetible, números validados.
- **`ValueEnum`** para valores cerrados; **`Subcommand`** (un enum) para subcomandos, tratados con `match`.
- En los tests, **`try_parse_from`** en vez de `parse()`, y la lógica en una función que devuelve el resultado.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Dependencia](../../glosario/33-cli/dependencia.md) · [CLI](../../glosario/33-cli/cli.md) · [Argumento / flag](../../glosario/33-cli/argumento-flag.md) · [Subcomando](../../glosario/33-cli/subcomando.md) · [Derive macro](../../glosario/33-cli/derive-macro.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 32 · Testing](../32-testing/README.md) · [Índice](../../README.md#hoja-de-ruta) · [34 · JSON con serde →](../34-json/README.md)
<!-- /nav -->
