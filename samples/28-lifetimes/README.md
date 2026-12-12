# 28 · Lifetimes (tiempos de vida)

> Rust Book: capítulo 10.3 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p lifetimes` · Tests: `cargo test -p lifetimes`

<!-- nav -->
[← 27 · dyn, derive y traits estándar](../27-dyn-derive-traits-estandar/README.md) · [Índice](../../README.md#hoja-de-ruta) · [29 · Closures →](../29-closures/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es una **referencia colgante** y por qué Rust no las permite;
- qué es el **lifetime** (tiempo de vida) de un valor y de una referencia;
- por qué a veces el compilador te pide escribir **`'a`**, y qué significa;
- por qué la mayoría de las veces **no** hace falta escribirlo (reglas de *elisión*);
- cómo guardar referencias dentro de un **struct**;
- qué es **`'static`**;
- la salida fácil: usar `String` en vez de `&str`.

Esta lección se apoya mucho en las lecciones [16](../16-ownership/README.md) (ownership, `drop`, bloques) y [17](../17-borrowing/README.md) (referencias `&`, préstamos). Si no las tienes frescas, repásalas primero.

---

## Conceptos desde cero

### 1. Repaso: una referencia es un préstamo

En la lección 17 viste que `&x` es una **referencia**: una forma de usar un valor sin quedártelo, como pedir prestado un libro. El dueño sigue siendo el que lo creó.

Y en la lección 16 viste que cada valor **muere** (se libera su memoria) cuando termina el bloque `{ }` donde se creó.

Junta las dos ideas y aparece un problema: **¿qué pasa si el dueño muere mientras alguien tiene su libro prestado?**

### 2. El problema: referencias colgantes

```rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;      // r apunta a x
    }                // ← x muere aquí
    println!("{r}"); // ¿a qué apunta r ahora?
}
```

`r` apuntaría a una memoria que ya se liberó. Eso se llama **referencia colgante** (*dangling reference*). En C es uno de los bugs más peligrosos: el programa puede leer basura, fallar al azar o abrir un agujero de seguridad.

Rust no lo deja compilar:

```text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;      // r apunta a x
  |             ^^ borrowed value does not live long enough
6 |     }                // ← x muere aquí
  |     - `x` dropped here while still borrowed
7 |     println!("{r}"); // ¿a qué apunta r ahora?
  |                - borrow later used here
```

Lee el mensaje de abajo arriba, que cuenta la historia: "`x` se declara en la línea 4, se presta en la 5, muere en la 6 **mientras sigue prestado**, y el préstamo se usa después en la 7".

**Analogía:** es como apuntar en tu agenda la dirección de un amigo que se muda mañana. Hoy la dirección sirve; pasado mañana te lleva a una casa vacía. Rust comprueba, **antes de ejecutar**, que nunca uses una dirección después de la mudanza.

**Arreglo:** que el valor viva lo suficiente, o no usar una referencia (copiar o mover el valor):

```rust
let r;
{
    let x = 5;
    r = x;          // copia el 5, no un préstamo
}
println!("{r}");    // ✅ 5
```

### 3. Qué es un lifetime

El **lifetime** (tiempo de vida) de un valor es el **tramo de código durante el que existe**: desde que se crea hasta que termina su bloque.

El lifetime de una referencia es el tramo durante el que se **usa**. La regla de Rust es una sola:

> **Una referencia nunca puede vivir más que el valor al que apunta.**

```text
fn main() {
    let r;                 ─────────────┐ r existe
    {                                   │
        let x = 5;         ──┐ x existe │
        r = &x;              │          │
    }                      ──┘          │ ← x muere
    println!("{r}");                    │ ← r todavía se usa: ❌
}                          ─────────────┘
```

La parte del compilador que hace esta comprobación es el **borrow checker** (comprobador de préstamos), el mismo de la lección 17. Normalmente lo hace solo, sin que escribas nada. Pero hay casos en que necesita una pista.

### 4. Cuando el compilador necesita ayuda: `'a`

Una función que recibe dos textos y devuelve el más largo:

```rust
fn mas_largo(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:35
  |
1 | fn mas_largo(x: &str, y: &str) -> &str {
  |                 ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
1 | fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
  |             ++++     ++          ++          ++
```

El mensaje explica el problema: la función devuelve una referencia, pero **¿a qué apunta?, ¿a `x` o a `y`?** Depende de cuál sea más largo, y eso solo se sabe al ejecutar. Sin saberlo, el compilador no puede comprobar la regla de la sección 3 en el código que **llama** a la función.

Importante: Rust decide esto **mirando solo la firma** de la función, nunca su cuerpo. La firma es el contrato, y tiene que bastar.

La solución es la que propone el compilador:

```rust
fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

Cómo se lee:

| Parte | Significado |
|---|---|
| `<'a>` | "voy a hablar de un tiempo de vida al que llamo `'a`" (igual que `<T>` declara un tipo genérico) |
| `x: &'a str, y: &'a str` | "`x` e `y` viven, como mínimo, durante `'a`" |
| `-> &'a str` | "lo que devuelvo es válido durante `'a`" |

En resumen: **el resultado vale mientras vivan los dos parámetros**. El compilador toma como `'a` el tramo en que **ambos** están vivos, es decir, el más corto.

Los lifetimes se escriben con un apóstrofo y un nombre corto: `'a`, `'b`... El nombre no importa; `'a` es la convención.

### 5. `'a` no alarga la vida de nada

Esto confunde a todo el mundo al principio: escribir `'a` **no cambia cuánto vive ningún valor**. Solo **describe** la relación entre las referencias, para que el compilador pueda comprobarla.

Es como poner en un contrato "el préstamo dura mientras dure el alquiler": no alarga el alquiler, solo deja escrito de qué depende el préstamo.

Por eso esto sigue sin compilar, aunque `mas_largo` lleve `'a`:

```rust
fn main() {
    let a = String::from("rust");
    let resultado;
    {
        let b = String::from("lifetimes");
        resultado = mas_largo(&a, &b);
    }                          // ← b muere
    println!("{resultado}");   // ❌ resultado podría apuntar a b
}
```

```text
error[E0597]: `b` does not live long enough
  --> src/main.rs:10:35
   |
 9 |         let b = String::from("lifetimes");
   |             - binding `b` declared here
10 |         resultado = mas_largo(&a, &b);
   |                                   ^^ borrowed value does not live long enough
11 |     }                          // ← b muere
   |     - `b` dropped here while still borrowed
12 |     println!("{resultado}");   // ❌ resultado podría apuntar a b
   |                --------- borrow later used here
```

Fíjate en que el compilador no sabe si `resultado` apuntará a `a` o a `b` (aquí sería `b`, pero eso se sabe al ejecutar). Gracias a `'a` sabe que **podría** ser cualquiera de los dos, y por tanto solo es válido mientras vivan los dos. Con todo en el mismo bloque, funciona:

```rust
let a = String::from("rust");
let b = String::from("lifetimes");
println!("{}", mas_largo(&a, &b));
```

```text
lifetimes
```

### 6. Por qué casi nunca escribes `'a`: elisión

Llevas 11 lecciones usando referencias sin escribir un solo lifetime. Es porque el compilador aplica unas **reglas de elisión** (*elision*, omisión) que deducen los casos obvios:

```rust
fn primera_palabra(texto: &str) -> &str {
    texto.split(' ').next().unwrap_or("")
}

let frase = String::from("buenos días a todos");
println!("{}", primera_palabra(&frase));
```

```text
buenos
```

Aquí solo **hay una referencia de entrada**, así que el resultado solo puede venir de ella. El compilador lo rellena por ti: internamente es `fn primera_palabra<'a>(texto: &'a str) -> &'a str`.

Las tres reglas:

1. Cada parámetro que es una referencia recibe su propio lifetime.
2. Si hay **exactamente una** referencia de entrada, la salida recibe su lifetime.
3. Si es un método con **`&self`** o `&mut self`, la salida recibe el lifetime de `self`.

Si después de aplicarlas sigue habiendo dudas (como en `mas_largo`, con dos entradas y sin `self`), el compilador te pide que lo escribas tú. **Solo hace falta `'a` cuando hay ambigüedad.**

### 7. No se puede devolver una referencia a algo que muere en la función

```rust
fn crear() -> &str {
    let s = String::from("hola");
    &s                     // s muere al acabar la función
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:15
  |
1 | fn crear() -> &str {
  |               ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn crear() -> &'static str {
  |                +++++++
help: instead, you are more likely to want to return an owned value
  |
1 - fn crear() -> &str {
1 + fn crear() -> String {
```

"No hay ningún valor del que se pueda tomar prestado": `s` se crea dentro de la función y muere al salir. Ningún `'a` lo arregla, porque el problema no es de anotación, es real.

La solución es la segunda sugerencia del compilador: **devolver el valor, no un préstamo**. Así el valor se mueve a quien llama, que pasa a ser su dueño:

```rust
fn crear() -> String {
    let s = String::from("hola");
    s
}
```

```text
hola
```

### 8. Structs que guardan referencias

Un struct también puede guardar una referencia en vez de un valor propio. Pero entonces tiene que declarar un lifetime:

```rust
struct Extracto {
    parte: &str,
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:12
  |
2 |     parte: &str,
  |            ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct Extracto<'a> {
2 ~     parte: &'a str,
```

Con el lifetime:

```rust
#[derive(Debug)]
struct Extracto<'a> {
    parte: &'a str,
}

impl<'a> Extracto<'a> {
    fn new(texto: &'a str) -> Extracto<'a> {
        let primera_frase = texto.split('.').next().unwrap_or("");
        Extracto { parte: primera_frase }
    }
}

fn main() {
    let novela = String::from("Llámame Ismael. Hace algunos años...");
    let e = Extracto::new(&novela);
    println!("{:?}", e);
}
```

```text
Extracto { parte: "Llámame Ismael" }
```

`struct Extracto<'a>` se lee: "un `Extracto` **no puede vivir más que el texto que tiene prestado**". `e.parte` no es una copia: apunta a un trozo de `novela`.

Por eso no se puede liberar el texto mientras el extracto se usa:

```rust
let e = Extracto::new(&novela);
drop(novela);              // ❌ novela está prestada a e
println!("{:?}", e);
```

```text
error[E0505]: cannot move out of `novela` because it is borrowed
  |
  |     let e = Extracto::new(&novela);
  |                           ------- borrow of `novela` occurs here
  |     drop(novela);
  |          ^^^^^^ move out of `novela` occurs here
  |     println!("{:?}", e);
  |                      - borrow later used here
```

**Ventaja:** no se copia el texto. Con textos grandes (un archivo de log, una petición HTTP) ahorra memoria y tiempo. Se llama código *zero-copy*.

### 9. La salida fácil: guardar `String` en vez de `&str`

Si un struct con lifetimes te complica la vida, **guarda un `String`**. El struct pasa a ser dueño de su texto y desaparecen los lifetimes:

```rust
#[derive(Debug)]
struct ExtractoPropio {
    parte: String,       // propio, no prestado
}

let ep = ExtractoPropio { parte: String::from("Llámame Ismael") };
drop(novela);            // ✅ ep no depende de novela
println!("{:?}", ep);
```

```text
ExtractoPropio { parte: "Llámame Ismael" }
```

El precio es una copia del texto, que casi siempre es despreciable. **Regla práctica:** empieza con `String`. Pasa a `&'a str` solo si mides que la copia importa.

En el código de backend (Axum, Loco) casi todos los structs guardan `String`. Los lifetimes aparecen sobre todo en funciones pequeñas y en librerías que procesan texto.

### 10. `'static`: vive todo el programa

`'static` es un lifetime especial: **dura todo el programa**. Los textos escritos entre comillas en el código lo tienen, porque se guardan dentro del propio ejecutable:

```rust
fn saludo() -> &'static str {
    "hola, mundo"          // está en el ejecutable: nunca muere
}

println!("{}", saludo());
```

```text
hola, mundo
```

Por eso esta función sí puede devolver una referencia sin recibir ninguna: apunta a algo que existe siempre.

**Cuidado con la sugerencia del compilador.** A veces, ante un error de lifetimes, propone `'static`. Casi nunca es la solución: no puedes convertir en `'static` algo que se crea durante la ejecución (como el `String` de la sección 7). Si lo ves, la solución suele ser devolver un valor propio (`String`).

Lo volverás a ver en `T: 'static`, que pide `thread::spawn` ([lección 36](../36-concurrencia/README.md)). Allí significa algo un poco distinto: "este tipo no contiene préstamos que puedan caducar".

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p lifetimes`:

```text
── básico ──
más largo: lifetimes
── intermedio ──
Extracto { parte: "Llámame Ismael" } → 2 palabras
primera letra: L
── avanzado ──
fijo
hola es 'static
tokens: ["let", "x", "=", "42", ";"]
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `mas_largo`, `basico()` | `'a` en una función con dos referencias; el error E0597 comentado (secciones 2–5) |
| 🟡 Intermedio | `Extracto<'a>`, `primera_letra`, `intermedio()` | Struct con referencia; elisión en métodos con `&self` y con una sola entrada (secciones 6 y 8) |
| 🔴 Avanzado | `primero`, `SALUDO`, `Tokenizador<'a>`, `avanzado()` | Dos lifetimes distintos, `'static` y un tokenizador *zero-copy* (sección 10) |

**Del código, lo que no se ha explicado arriba:**
- `fn primero<'a>(x: &'a str, _y: &str) -> &'a str`: el resultado solo depende de `x`, así que solo `x` lleva `'a`. `y` puede vivir menos sin problema. Poner `'a` en todo restringe de más.
- `Tokenizador` divide un texto en palabras (*tokens*) sin copiar nada: cada token es un trozo del texto original. `siguiente` devuelve `Option<&'a str>`, atado al **texto** y no al tokenizador, para que los tokens sigan valiendo después de descartar el tokenizador.
- `while let Some(tok) = t.siguiente() { ... }` repite mientras `siguiente` devuelva `Some` (lección 19).
- `s.get(..1)` toma el primer byte del texto sin hacer panic si está vacío (devuelve `None`).
- El test `tokenizador_zero_copy` comprueba con `as_ptr()` (la dirección de memoria) que los tokens apuntan **dentro** del texto original.

## Si vienes de JS/NestJS

JavaScript no tiene nada parecido: el **recolector de basura** (*garbage collector*) mantiene vivo un objeto mientras alguien lo referencie, así que una referencia nunca queda colgando. El precio es que el recolector se ejecuta en segundo plano y consume memoria y tiempo.

Rust no tiene recolector: libera la memoria al final de cada bloque (lección 16). Los lifetimes son la forma de demostrar, **al compilar**, que nunca usas algo ya liberado. Mismo resultado que JS (sin referencias colgantes), sin el coste del recolector.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `E0597: ... does not live long enough` | Usar una referencia después de que muera el valor | Mover el valor a un bloque más externo, o no usar referencia |
| `E0106: missing lifetime specifier` en una función | Devuelve `&` y hay varias entradas posibles | Añadir `<'a>` como sugiere el compilador |
| `E0106` con "no value for it to be borrowed from" | Devolver `&` de algo creado dentro de la función | Devolver el valor propio (`String`, `Vec`...) |
| `E0106` en un struct | Campo `&str` sin lifetime | `struct X<'a> { campo: &'a str }`, o usar `String` |
| `E0505: cannot move out of ... because it is borrowed` | Mover o liberar algo que un struct tiene prestado | Usar el struct antes, o guardar `String` en el struct |

## Cómo funciona Rust por dentro

**Los lifetimes solo existen al compilar.** No generan código, no ocupan memoria y no hacen nada al ejecutar. Son información que el borrow checker usa para demostrar que cada referencia vive menos que lo que apunta. Si la demostración falla, el programa no compila.

**Cómo elige `'a`.** Al llamar a `mas_largo(&a, &b)`, el compilador busca el tramo de código más largo en que **ambas** referencias son válidas y lo llama `'a`. Después comprueba que el resultado no se use fuera de ese tramo.

**El borrow checker trabaja por usos, no por bloques.** Una referencia "vive" hasta su **último uso**, no hasta el final del bloque. Por eso esto compila aunque parezca que hay dos préstamos a la vez:

```rust
let mut s = String::from("a");
let r = &s;
println!("{r}");   // último uso de r
s.push('b');       // ✅ r ya no se usa
```

**Por qué la firma es el contrato.** Rust no mira el cuerpo de una función para decidir los lifetimes. Así, si cambias el cuerpo de `mas_largo`, el código que la llama no se rompe mientras la firma no cambie.

## Resumen

- Una **referencia colgante** apunta a memoria ya liberada. Rust no las permite.
- El **lifetime** es el tramo de código durante el que un valor existe o una referencia se usa. Regla: **una referencia no puede vivir más que su valor**.
- **`'a`** no cambia cuánto vive nada: describe de qué entradas depende una referencia devuelta.
- Solo hace falta escribirlo cuando hay **ambigüedad** (varias referencias de entrada sin `self`); el resto lo deduce la **elisión**.
- No se puede devolver `&` de algo creado dentro de la función: devuelve el valor (`String`).
- Un **struct con `&`** necesita `<'a>` y no puede vivir más que lo que tiene prestado. Si complica, usa `String`.
- **`'static`** = vive todo el programa (textos literales). Rara vez es la solución a un error.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Lifetime](../../glosario/28-lifetimes/lifetime.md) · [Anotación de lifetime (`'a`)](../../glosario/28-lifetimes/anotacion-de-lifetime-a.md) · [Elisión de lifetimes](../../glosario/28-lifetimes/elision-de-lifetimes.md) · [`'static`](../../glosario/28-lifetimes/static.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 27 · dyn, derive y traits estándar](../27-dyn-derive-traits-estandar/README.md) · [Índice](../../README.md#hoja-de-ruta) · [29 · Closures →](../29-closures/README.md)
<!-- /nav -->
