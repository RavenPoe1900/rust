# 18 · Structs y métodos

> Rust Book: capítulo 5 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p structs` · Tests: `cargo test -p structs`

<!-- nav -->
[← 17 · Referencias y borrowing](../17-borrowing/README.md) · [Índice](../../README.md#hoja-de-ruta) · [19 · Enums, Option y match →](../19-enums/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **struct**: un tipo propio que agrupa datos relacionados;
- cómo crear un struct, leer y modificar sus **campos**;
- qué es un **método** y cómo se añaden con **`impl`**;
- la diferencia entre `&self`, `&mut self` y `self`;
- qué es una **función asociada** y el "constructor" `new`;
- qué hace **`#[derive(...)]`** y cómo imprimir y comparar tus tipos;
- cómo mostrar un tipo propio con `{}` (**`Display`**);
- los structs especiales: **tuple structs**, **newtypes** y **unit structs**.

Conviene haber leído las lecciones [16](../16-ownership/README.md) (move, `String`) y [17](../17-borrowing/README.md) (`&` y `&mut`).

---

## Conceptos desde cero

### 1. El problema: datos sueltos

Imagina que tu programa gestiona usuarios. Con lo que sabes hasta ahora, cada dato iría en una variable suelta:

```rust
let nombre = "Ana";
let email = "ana@mail.com";
let activo = true;
```

Con un usuario funciona, pero ¿y con cien? ¿Y si una función necesita "un usuario"? Tendrías que pasarle tres parámetros, y nada impediría mezclar el email de un usuario con el nombre de otro. Una tupla (`("Ana", "ana@mail.com", true)`) agrupa los datos, pero `.0`, `.1` y `.2` no dicen qué es cada uno.

Lo que necesitas es **un tipo propio** llamado `Usuario` que agrupe esos datos **con nombre**.

### 2. Struct: crear tu propio tipo

Un **struct** (de *structure*, "estructura") es un tipo que **defines tú** y que agrupa varios datos relacionados. Cada dato se llama **campo** y tiene un nombre y un tipo.

Es como una **ficha** o un **formulario**: la definición del struct es la plantilla en blanco (qué casillas tiene), y cada valor concreto es una ficha rellena.

**Definir** el struct (la plantilla). Se escribe fuera de las funciones, y su nombre empieza por mayúscula:

```rust
struct Usuario {
    nombre: String,
    email: String,
    activo: bool,
    accesos: u64,
}
```

**Crear un valor** (rellenar una ficha). Se llama **instancia**. Hay que dar valor a **todos** los campos, en cualquier orden:

```rust
let u = Usuario {
    nombre: String::from("Ana"),
    email: String::from("ana@mail.com"),
    activo: true,
    accesos: 0,
};
```

**Leer un campo** con un punto:

```rust
println!("{} <{}> {}", u.nombre, u.email, u.activo);
```

```text
Ana <ana@mail.com> true
```

Si olvidas un campo, no compila:

```rust
let u = Usuario { nombre: String::from("Ana") };
```

```text
error[E0063]: missing fields `accesos`, `activo` and `email` in initializer of `Usuario`
```

Si vienes de TypeScript: un struct es como una `class` con solo propiedades, o como una `interface` que además existe al ejecutar.

### 3. Modificar campos

Para cambiar un campo, **la instancia entera** tiene que ser `mut`. En Rust no se puede marcar un solo campo como modificable.

```rust
let u = Usuario { /* ... */ accesos: 0 };
u.accesos = 1;
```

```text
error[E0594]: cannot assign to `u.accesos`, as `u` is not declared as mutable
help: consider changing this to be mutable
  |
1 |     let mut u = Usuario { /* ... */ };
  |         +++
```

Con `mut`:

```rust
let mut u1 = crear_usuario(String::from("Luis"), String::from("luis@mail.com"));
u1.accesos += 1;
println!("{} {}", u1.nombre, u1.accesos);
```

```text
Luis 1
```

### 4. Funciones que crean structs y dos atajos

Lo normal es tener una función que crea la instancia con valores por defecto:

```rust
fn crear_usuario(nombre: String, email: String) -> Usuario {
    Usuario {
        nombre,          // atajo: equivale a `nombre: nombre`
        email,           // ídem
        activo: true,
        accesos: 0,
    }
}
```

**Atajo 1: campo con el mismo nombre que la variable.** Si la variable se llama igual que el campo, basta con escribirla una vez: `nombre` en lugar de `nombre: nombre`.

**Atajo 2: copiar el resto de campos de otra instancia** con `..otra`. Es útil para crear una variante de un valor que ya tienes:

```rust
let u2 = Usuario {
    email: String::from("otro@mail.com"), // este campo cambia
    ..u1.clone()                          // el resto, copiado de u1
};
println!("{:?}", u2);
```

```text
Usuario { nombre: "Luis", email: "otro@mail.com", activo: true, accesos: 1 }
```

(Se usa `u1.clone()` porque `..u1` **movería** los campos `String` de `u1` a `u2`, y `u1` dejaría de poder usarse; lección 16.)

### 5. Métodos: funciones que pertenecen a un tipo

Un **método** es una función que **pertenece a un tipo** y trabaja con una instancia concreta. Se llama con un punto detrás del valor: `r.area()`. Ya has usado muchos: `s.len()`, `s.push_str(...)`, `n.checked_add(1)`.

Los métodos se escriben dentro de un bloque **`impl`** (de *implementation*) con el nombre del tipo. Rust separa los **datos** (el `struct`) del **comportamiento** (el `impl`):

```rust
struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    fn area(&self) -> u32 {
        self.ancho * self.alto
    }

    fn es_cuadrado(&self) -> bool {
        self.ancho == self.alto
    }
}

fn main() {
    let r = Rectangulo { ancho: 10, alto: 5 };
    println!("{} {}", r.area(), r.es_cuadrado());
}
```

```text
50 false
```

El primer parámetro de un método es **`self`**, que representa **la instancia sobre la que se llama el método**. En `r.area()`, dentro de `area`, `self` es `r`. Es como el `this` de JavaScript o TypeScript, pero escrito de forma explícita.

Un método puede recibir más parámetros después de `self`:

```rust
impl Rectangulo {
    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }
}

let r = Rectangulo { ancho: 10, alto: 5 };
let c = Rectangulo { ancho: 3, alto: 3 };
println!("{}", r.puede_contener(&c));
```

```text
true
```

Llamar a un método con un nombre que no existe:

```rust
r.perimetro();
```

```text
error[E0599]: no method named `perimetro` found for struct `Rectangulo` in the current scope
```

### 6. `&self`, `&mut self` y `self`

Cómo recibe el método a `self` decide **qué puede hacer** con la instancia. Son las mismas reglas de préstamo de las lecciones 16 y 17:

| Forma | Significa | El método puede... | Ejemplo |
|---|---|---|---|
| `&self` | presta la instancia para leer | consultar sus campos | `area`, `es_cuadrado` |
| `&mut self` | presta la instancia para modificar | cambiar sus campos | `escalar` |
| `self` | se queda con la instancia (la **mueve**) | transformarla o "consumirla"; después no se puede usar | `describir` |

**`&mut self`** para modificar:

```rust
impl Rectangulo {
    fn escalar(&mut self, factor: u32) {
        self.ancho *= factor;
        self.alto *= factor;
    }
}

let mut r2 = Rectangulo { ancho: 2, alto: 3 };   // tiene que ser mut
r2.escalar(10);
println!("{} {}", r2.ancho, r2.alto);
```

```text
20 30
```

Si la variable no es `mut`, no se puede llamar a un método `&mut self`:

```text
error[E0596]: cannot borrow `r` as mutable, as it is not declared as mutable
```

**`self`** a secas consume la instancia:

```rust
impl Rectangulo {
    fn describir(self) -> String {
        format!("rectángulo de {}x{}", self.ancho, self.alto)
    }
}

let r = Rectangulo { ancho: 2, alto: 3 };
let d = r.describir();
println!("{d}");
// println!("{}", r.ancho); → error: r se movió dentro de describir
```

```text
rectángulo de 2x3
```

```text
error[E0382]: borrow of moved value: `r`
note: `Rectangulo::describir` takes ownership of the receiver `self`, which moves `r`
```

**Regla práctica:** usa `&self` por defecto; `&mut self` si el método modifica; `self` solo si el método transforma la instancia en otra cosa.

**Un método es una función con un atajo.** `r.area()` es exactamente lo mismo que `Rectangulo::area(&r)`. El punto solo es una forma cómoda de escribirlo, y Rust añade el `&` o `&mut` por ti.

### 7. Funciones asociadas y el constructor `new`

Una **función asociada** es una función dentro de un `impl` que **no** recibe `self`. Pertenece al tipo, pero no trabaja sobre una instancia concreta. Se llama con `::`: `Tipo::funcion(...)`. Ya has usado una: `String::from("hola")`.

El uso más común es crear instancias. Por convención, el "constructor" se llama **`new`**:

```rust
impl Rectangulo {
    fn new(ancho: u32, alto: u32) -> Self {
        Self { ancho, alto }
    }

    fn cuadrado(lado: u32) -> Self {
        Self::new(lado, lado)
    }
}

let r = Rectangulo::new(10, 5);
let c = Rectangulo::cuadrado(3);
println!("{} {}", r.area(), c.es_cuadrado());
```

```text
50 true
```

**`Self`** (con mayúscula), dentro de un `impl`, es un atajo para el nombre del tipo: aquí `Self` es lo mismo que `Rectangulo`. No confundir con `self` (minúscula), que es la instancia.

| | Método | Función asociada |
|---|---|---|
| Primer parámetro | `self`, `&self` o `&mut self` | ninguno de esos |
| Cómo se llama | `valor.metodo()` | `Tipo::funcion()` |
| Para qué | trabajar con una instancia | crear instancias u operaciones generales del tipo |
| En TypeScript | método normal | método `static` |

### 8. `#[derive]`: comportamientos automáticos

Un struct nuevo no sabe hacer casi nada: ni imprimirse con `{:?}`, ni compararse con `==`, ni copiarse con `.clone()`.

```rust
struct Usuario { edad: u8 }
let u = Usuario { edad: 1 };
println!("{:?}", u);
```

```text
error[E0277]: `Usuario` doesn't implement `Debug`
help: consider annotating `Usuario` with `#[derive(Debug)]`
  |
1 + #[derive(Debug)]
2 | struct Usuario { edad: u8 }
```

**`#[derive(...)]`** encima del struct le pide a Rust que **escriba automáticamente** el código de esos comportamientos. Es un **atributo** (lección 08) que funciona como una macro: genera código al compilar.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Usuario {
    nombre: String,
    email: String,
    activo: bool,
    accesos: u64,
}
```

| Derive | Permite | Ejemplo |
|---|---|---|
| `Debug` | imprimir con `{:?}` y `{:#?}` | `println!("{:?}", u)` |
| `Clone` | copiar con `.clone()` | `let u2 = u.clone();` |
| `PartialEq` | comparar con `==` y `!=` | `u1 == u2` |
| `Copy` | copiarse solo al asignar, como los números (lección 16); solo si todos los campos son `Copy` | `let r2 = r;` y `r` sigue válida |
| `PartialOrd` | comparar con `<`, `>` | `Metros(1.5) < Metros(2.0)` |

```rust
println!("{:#?}", u1);
println!("{}", Rectangulo::new(1, 2) == Rectangulo::new(1, 2));
```

```text
Usuario {
    nombre: "Luis",
    email: "luis@mail.com",
    activo: true,
    accesos: 1,
}
true
```

`PartialEq` compara **campo a campo**: dos instancias son iguales si todos sus campos lo son.

### 9. `Display`: cómo se muestra tu tipo con `{}`

`{:?}` (Debug) muestra el valor **para programadores**, con todos sus campos. Para mostrarlo **a un usuario** con `{}`, tienes que decidir tú el formato, porque Rust no puede adivinarlo. Eso se hace implementando **`Display`**:

```rust
use std::fmt;

impl fmt::Display for Rectangulo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}×{}", self.ancho, self.alto)
    }
}

let r = Rectangulo::new(4, 3);
println!("{r} | {r:?}");
let texto = r.to_string(); // Display te da .to_string() gratis
println!("{texto}");
```

```text
4×3 | Rectangulo { ancho: 4, alto: 3 }
4×3
```

Cómo se lee: `impl fmt::Display for Rectangulo` significa "enseño a `Rectangulo` a cumplir el comportamiento `Display`". Hay que escribir una función `fmt` con exactamente esa forma, y dentro `write!` funciona como `format!`. Estos "comportamientos" que un tipo puede cumplir se llaman **traits**, y se explican a fondo en las lecciones [21](../21-errores/README.md) y [25](../25-traits/README.md). Por ahora, copia la plantilla y cambia solo la línea del `write!`.

### 10. Otros tipos de struct

**Tuple struct**: un struct cuyos campos no tienen nombre, solo posición. Útil cuando el significado es obvio:

```rust
#[derive(Debug)]
struct Color(u8, u8, u8);

let rojo = Color(255, 0, 0);
println!("{} {:?}", rojo.0, rojo);
```

```text
255 Color(255, 0, 0)
```

**Newtype**: un tuple struct con **un solo campo**, que sirve para darle significado a un valor. `Metros` y `Segundos` guardan los dos un `f64`, pero **son tipos distintos**, así que el compilador impide confundirlos:

```rust
struct Metros(f64);
struct Segundos(f64);

fn distancia(m: Metros) -> f64 { m.0 }

distancia(Segundos(3.0));
```

```text
error[E0308]: mismatched types
  |
  |     distancia(Segundos(3.0));
  |     --------- ^^^^^^^^^^^^^ expected `Metros`, found `Segundos`
```

Este tipo de error (confundir unidades, o pasar un id de usuario donde iba un id de producto) es muy común y muy caro en la vida real. Un newtype lo convierte en un error de compilación, y **no ocupa más memoria** que el `f64` que guarda.

**Unit struct**: un struct **sin campos**. No guarda datos; se usa cuando solo necesitas un tipo al que añadirle comportamiento:

```rust
struct Reloj;

impl Reloj {
    fn nombre(&self) -> &'static str {
        "reloj del sistema"
    }
}

println!("{}", Reloj.nombre());
```

```text
reloj del sistema
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p structs` y compara lo que sale con el código.

| Nivel | Qué hay | Qué verás |
|---|---|---|
| 🟢 Básico | `Usuario`, `crear_usuario()`, `basico()` | Definir, crear y modificar structs; los dos atajos; `{:?}` y `{:#?}` (secciones 2–4 y 8) |
| 🟡 Intermedio | `Rectangulo` con su `impl`, `intermedio()` | `new`, `cuadrado`, métodos `&self` y `&mut self` (secciones 5–7) |
| 🔴 Avanzado | `Metros`, `Reloj`, `impl Display`, `avanzado()` | Newtype, unit struct, `Display` y sumar `Metros` con `+` (secciones 9–10) |

**Del código que se explica más adelante:** `impl Add for Metros` enseña a `Metros` a sumarse con `+` (`Metros(1.5) + Metros(2.0)`). Es otro trait, como `Display`; los traits se explican en la [lección 25](../25-traits/README.md). `.into()` en `basico()` convierte `"ana"` en `String`.

## Si vienes de TypeScript / NestJS

| TypeScript | Rust |
|---|---|
| `class` con propiedades | `struct` |
| métodos dentro de la clase | métodos en un bloque `impl` aparte |
| `constructor(...)` | función asociada `fn new(...) -> Self` (es solo una convención) |
| `this` | `self`, `&self`, `&mut self` (explícito) |
| método `static` | función asociada (`Tipo::funcion()`) |
| `toString()` | `impl Display` |
| `extends` (herencia) | no existe: composición y traits |

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `missing field ... in initializer` | Crear la instancia sin todos los campos | Dar valor a todos los campos |
| `cannot assign to ..., as ... is not declared as mutable` | Cambiar un campo de una instancia sin `mut` | `let mut` |
| `cannot borrow ... as mutable` al llamar un método | Llamar a un método `&mut self` sobre una variable sin `mut` | `let mut` |
| `doesn't implement Debug` | `{:?}` sobre un tipo sin `Debug` | `#[derive(Debug)]` |
| `binary operation == cannot be applied` | Comparar un tipo sin `PartialEq` | `#[derive(PartialEq)]` |
| `doesn't implement std::fmt::Display` | `{}` sobre un tipo propio | Implementar `Display` o usar `{:?}` |
| `no method named ... found` | El método no existe o tiene otro nombre | Revisar el `impl` |
| `borrow of moved value` tras llamar un método | El método recibe `self` y consume la instancia | Usar `&self` o clonar antes |

## Cómo funciona Rust por dentro

**Un struct ocupa exactamente la suma de sus campos.** No hay datos ocultos como en los objetos de JavaScript. `Rectangulo { ancho: u32, alto: u32 }` ocupa 8 bytes. Rust puede reordenar los campos internamente para ahorrar espacio.

**Los métodos son funciones normales.** `r.area()` se convierte en `Rectangulo::area(&r)` al compilar. No hay búsqueda del método al ejecutar: la llamada se decide al compilar y suele ser tan rápida como si el código estuviera escrito ahí mismo.

**`derive` escribe el código por ti.** `#[derive(PartialEq)]` genera algo equivalente a `fn eq(&self, otro: &Self) -> bool { self.ancho == otro.ancho && self.alto == otro.alto }`. Por eso solo funciona si todos los campos también implementan `PartialEq`.

**Los newtypes no cuestan nada.** `struct Metros(f64)` ocupa lo mismo que un `f64` y genera el mismo código. Es un ejemplo de una idea central de Rust, las **abstracciones de coste cero**: puedes añadir seguridad y claridad sin hacer el programa más lento.

**Sin herencia.** En lugar de clases que heredan de otras, Rust combina structs dentro de structs (composición) y comparte comportamientos con traits (lección 25). Así se evitan las jerarquías de clases rígidas y difíciles de cambiar.

## Resumen

- Un **struct** es un tipo propio que agrupa **campos** con nombre; se crea dando valor a todos y se lee con `valor.campo`.
- Para modificar un campo, la instancia entera debe ser `mut`.
- Atajos: `nombre` en vez de `nombre: nombre`, y `..otra` para copiar el resto de campos.
- Los **métodos** van en un bloque `impl` y reciben `&self` (leer), `&mut self` (modificar) o `self` (consumir).
- Una **función asociada** no recibe `self` y se llama con `Tipo::funcion()`; `new` es el constructor por convención. `Self` = el tipo.
- **`#[derive(Debug, Clone, PartialEq)]`** añade imprimir, clonar y comparar.
- **`impl Display`** decide cómo se muestra el tipo con `{}`.
- **Tuple struct**: campos sin nombre. **Newtype**: un campo, para dar significado. **Unit struct**: sin campos.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Struct](../../glosario/18-structs/struct.md) · [Campo](../../glosario/18-structs/campo.md) · [Bloque `impl`](../../glosario/18-structs/bloque-impl.md) · [Método](../../glosario/18-structs/metodo.md) · [Función asociada](../../glosario/18-structs/funcion-asociada.md) · [`self`](../../glosario/18-structs/self.md) · [Derive](../../glosario/18-structs/derive.md) · [Debug (`{:?}`)](../../glosario/18-structs/debug.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 17 · Referencias y borrowing](../17-borrowing/README.md) · [Índice](../../README.md#hoja-de-ruta) · [19 · Enums, Option y match →](../19-enums/README.md)
<!-- /nav -->
