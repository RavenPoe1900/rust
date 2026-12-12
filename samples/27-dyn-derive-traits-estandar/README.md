# 27 · dyn, derive y traits estándar

> Rust Book: capítulos 17.2 (trait objects) y apéndice C (derive) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p dyn-derive` · Tests: `cargo test -p dyn-derive`

<!-- nav -->
[← 26 · Genéricos](../26-genericos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [28 · Lifetimes (tiempos de vida) →](../28-lifetimes/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- cómo guardar **tipos distintos en una misma lista** con `Box<dyn Trait>`;
- cuándo usar genéricos y cuándo `dyn`;
- qué hace `#[derive(...)]` y qué traits se pueden derivar;
- los traits estándar `Default`, `From` e `Into`.

Conviene haber leído las lecciones [25](../25-traits/README.md) (traits) y [26](../26-genericos/README.md) (genéricos).

---

## Conceptos desde cero

### 1. Tipos mezclados en una lista: `Box<dyn Trait>`

Un `Vec` solo guarda elementos **del mismo tipo**. Así que esto no funciona, aunque los dos cumplan `Sonido`:

```rust
let animales = vec![Perro, Gato];
```

```text
error[E0308]: mismatched types
  |
7 |     let animales = vec![Perro, Gato];
  |                                ^^^^ expected `Perro`, found `Gato`
```

Y no se arregla con un genérico: `Vec<T>` también significa "todos del mismo tipo `T`".

La solución es **`Box<dyn Sonido>`**, que significa "una caja con **algo que cumple `Sonido`**, no sé qué tipo exacto":

```rust
fn main() {
    let animales: Vec<Box<dyn Sonido>> = vec![
        Box::new(Perro),
        Box::new(Gato),
        Box::new(Vaca),
    ];

    for a in &animales {
        println!("{}", a.hacer_sonido());
    }
}
```

```text
¡Guau!
¡Miau!
¡Muuu!
```

- **`dyn Sonido`** (de *dynamic*) = "algún tipo que cumple `Sonido`, que se sabrá mientras el programa corre".
- **`Box`** guarda el valor en el **heap** (lección 16). Hace falta porque un `Perro` y una `Vaca` pueden ocupar tamaños distintos, y la lista necesita que todos sus elementos midan lo mismo: lo que se guarda en la lista es el `Box` (un puntero, siempre del mismo tamaño), y el animal va en el heap.

También sirve para **devolver** tipos distintos según una condición:

```rust
fn crear_animal(tipo: &str) -> Box<dyn Sonido> {
    if tipo == "perro" { Box::new(Perro) } else { Box::new(Gato) }
}

println!("{}", crear_animal("perro").hacer_sonido());
```

```text
¡Guau!
```

### 2. Genéricos o `dyn`: cuándo usar cada uno

Los dos permiten escribir código que sirve para varios tipos, pero funcionan distinto:

| | Genérico / `impl Trait` | `dyn Trait` |
|---|---|---|
| Quién decide el tipo | el **compilador**, al compilar | el **programa**, mientras corre |
| Cómo lo hace | crea una copia de la función para cada tipo usado (*monomorfización*) | busca el método en una tabla (*vtable*) cada vez que se llama |
| Velocidad | la máxima | un poco más lento (una búsqueda extra por llamada) |
| Tipos mezclados en una lista | ❌ | ✅ |
| Cuándo usarlo | **por defecto** | cuando necesitas mezclar tipos, o el tipo depende de algo que se sabe al ejecutar |

**Regla práctica:** usa genéricos o `impl Trait`; pasa a `Box<dyn Trait>` solo cuando el compilador no te deje mezclar tipos.

### 3. `#[derive]`: traits gratis

Algunos traits de la librería estándar son tan mecánicos que el compilador los puede escribir por ti. `#[derive(...)]` encima de un struct o enum le pide que lo haga:

```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Punto {
    x: i32,
    y: i32,
}

fn main() {
    let a = Punto { x: 1, y: 2 };
    let b = a.clone();               // Clone
    println!("{:?}", a);             // Debug
    println!("{}", a == b);          // PartialEq
    println!("{:?}", Punto::default()); // Default
}
```

```text
Punto { x: 1, y: 2 }
true
Punto { x: 0, y: 0 }
```

| Trait | Qué te da |
|---|---|
| `Debug` | imprimir con `{:?}` |
| `Clone` | `.clone()`, una copia independiente |
| `Copy` | se copia solo al asignar, como un `i32` (solo para tipos pequeños sin heap) |
| `PartialEq` | comparar con `==` y `!=` |
| `PartialOrd` | comparar con `<` y `>` |
| `Default` | `Tipo::default()`, un valor "vacío" (0, `false`, `""`...) |
| `Hash` | usarlo como clave de un `HashMap` (junto con `Eq`) |

Sin el derive, esas operaciones no existen, y el compilador te sugiere añadirlo:

```text
error[E0277]: `Punto` doesn't implement `Debug`
help: consider annotating `Punto` with `#[derive(Debug)]`
```

```text
error[E0369]: binary operation `==` cannot be applied to type `Punto`
help: consider annotating `Punto` with `#[derive(PartialEq)]`
```

### 4. `Default`, `From` e `Into`

**`Default`** da un valor inicial. Combinado con `..Default::default()` permite rellenar solo los campos que te interesan:

```rust
#[derive(Debug, Default)]
struct Config {
    puerto: u16,
    debug: bool,
    nombre: String,
}

let c = Config { puerto: 8080, ..Default::default() };
println!("{:?}", c);
```

```text
Config { puerto: 8080, debug: false, nombre: "" }
```

**`From`** define cómo **convertir** un tipo en otro. Ya lo usaste en la lección 21 para que `?` convirtiera errores:

```rust
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let f = Fahrenheit::from(Celsius(100.0));
    println!("{}", f.0);

    let f2: Fahrenheit = Celsius(0.0).into();   // Into: gratis al implementar From
    println!("{}", f2.0);
}
```

```text
212
32
```

**`Into`** es la misma conversión vista desde el otro lado: si escribes `From<A> for B`, Rust te da gratis `a.into()` para obtener un `B`. Con `into()` hay que decir el tipo de destino (`let f2: Fahrenheit`), porque un valor puede convertirse en muchas cosas.

Lo has usado sin saberlo: `let s: String = "hola".into();` funciona porque la librería estándar tiene `impl From<&str> for String`.

---

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p dyn-derive` y compara lo que sale con el código:

```text
── básico ──
círculo → 3.14
cuadrado → 4.00
área total: 7.14
── intermedio ──
Usuario { nombre: "Ana", edad: 30 }
¿iguales? true
por defecto: Usuario { nombre: "", edad: 0 }
── avanzado ──
Config { puerto: 8080, debug: false }
Config { puerto: 3000, debug: false }
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `trait Figura`, `Circulo`, `Cuadrado`, `area_total()`, `basico()` | Una lista `Vec<Box<dyn Figura>>` con figuras de tipos distintos |
| 🟡 Intermedio | `Usuario`, `intermedio()` | `#[derive(Debug, Clone, PartialEq, Default)]` |
| 🔴 Avanzado | `Config`, `impl From<u16> for Config`, `avanzado()` | `..Default::default()`, `From` y el `Into` que viene gratis |

`struct Circulo(f64);` es un *tuple struct*: un struct cuyos campos no tienen nombre y se leen con `.0` ([lección 18](../18-structs/README.md)). `String::new()` crea un texto vacío, que es el valor por defecto de un `String`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0308: expected Circulo, found Cuadrado` en un `vec!` | Mezclar tipos distintos en un `Vec` | `Vec<Box<dyn Trait>>` |
| `doesn't implement Debug` / `binary operation == cannot be applied` | Falta el derive | `#[derive(Debug, PartialEq)]` |
| `type annotations needed` con `.into()` | Rust no sabe a qué tipo convertir | Escribir el tipo: `let x: Tipo = valor.into();` |

## Si vienes de JS/NestJS

| TS | Rust |
|---|---|
| `Figura[]` con objetos de clases distintas | `Vec<Box<dyn Figura>>` |
| Constructor con valores por defecto | `#[derive(Default)]` + `..Default::default()` |

## Cómo funciona Rust por dentro

**`dyn` y la vtable.** Un `Box<dyn Figura>` guarda dos punteros: uno a los datos (el círculo) y otro a una **tabla de funciones** (*vtable*) con los métodos de `Figura` para ese tipo concreto. Al llamar a `f.area()`, el programa mira en la tabla qué función toca. Es el mismo mecanismo que los métodos virtuales de Java o C++.

**Genéricos o `dyn`.** Con genéricos, el compilador sabe el tipo y llama directamente (más rápido, pero una lista solo puede tener un tipo). Con `dyn`, el tipo se descubre al ejecutar (un poco más lento, pero permite mezclar). Usa genéricos por defecto y `dyn` cuando necesites mezclar tipos.

## Resumen

- **`Box<dyn Trait>`** = tipos distintos en una misma lista; el método se elige al ejecutar.
- Usa genéricos por defecto y `dyn` solo para mezclar tipos.
- **`#[derive(...)]`** escribe traits estándar por ti (`Debug`, `Clone`, `PartialEq`, `Default`...).
- **`From`** da conversiones; `Into` viene gratis al implementar `From`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Box](../../glosario/27-dyn-derive-traits-estandar/box.md) · [Despacho dinámico](../../glosario/27-dyn-derive-traits-estandar/despacho-dinamico.md) · [`dyn Trait`](../../glosario/27-dyn-derive-traits-estandar/dyn-trait.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 26 · Genéricos](../26-genericos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [28 · Lifetimes (tiempos de vida) →](../28-lifetimes/README.md)
<!-- /nav -->
