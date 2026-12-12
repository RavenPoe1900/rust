# 16 · Ownership

> Rust Book: 4.1 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p ownership` · Tests: `cargo test -p ownership`

<!-- nav -->
[← 15 · match, patrones y let else](../15-match-patrones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [17 · Referencias y borrowing →](../17-borrowing/README.md)
<!-- /nav -->

## Qué vas a aprender

Esta es **la lección más importante del curso**: el *ownership* (propiedad) es lo que hace a Rust distinto de los demás lenguajes. Aprenderás:

- qué es la **memoria** y por qué hay que **liberarla**;
- las dos zonas de memoria, **stack** y **heap**, y qué se guarda en cada una;
- la diferencia entre **`String`** y **`&str`**;
- las **3 reglas del ownership**: cada valor tiene un dueño;
- qué es **mover** un valor (*move*) y por qué después no puedes usar la variable original;
- cómo hacer copias con **`.clone()`** y qué tipos se copian solos (**`Copy`**);
- cuándo y en qué orden se libera la memoria (**`drop`**).

Conviene haber leído las lecciones [01](../01-hola-mundo/README.md) a [15](../15-match-patrones/README.md): funciones, variables, tipos y bloques.

---

## Conceptos desde cero

### 1. La memoria y el problema de liberarla

Cuando tu programa crea un valor (un número, un texto, una lista), lo guarda en la **memoria RAM** del ordenador. La memoria es limitada, así que cuando un valor ya no se necesita hay que **liberarla**, es decir, devolver ese espacio para que se pueda reutilizar.

Los lenguajes resuelven esto de tres formas:

| Forma | Lenguajes | Cómo funciona | Problema |
|---|---|---|---|
| **Manual** | C, C++ | Tú escribes cuándo liberar (`free`) | Si te olvidas, se pierde memoria; si liberas dos veces o usas algo ya liberado, el programa falla o se vuelve inseguro |
| **Recolector de basura** (*garbage collector*) | JavaScript, Java, Python, Go | Un proceso revisa de vez en cuando qué ya no se usa y lo libera | Consume recursos y pausa el programa en momentos impredecibles |
| **Ownership** | **Rust** | El compilador sabe **exactamente** cuándo deja de usarse cada valor y añade la liberación en ese punto | Tienes que aprender sus reglas (esta lección) |

Rust consigue lo mejor de los dos mundos: la memoria se libera **automáticamente** (como en JavaScript) y **sin coste** al ejecutar (como en C). El precio es que el compilador comprueba unas reglas, y si no las cumples, no compila.

### 2. Stack y heap: las dos zonas de memoria

Un programa usa dos zonas de memoria distintas.

**El stack (pila).** Imagina una **pila de platos**: pones platos encima y los quitas de arriba. Es muy rápida y ordenada. Cada vez que se llama a una función, sus variables se apilan; cuando la función termina, se quitan todas de golpe.

- Solo puede guardar datos de **tamaño fijo y conocido** al compilar: un `i32` (4 bytes), un `bool`, una tupla de números...
- Se libera **sola** al terminar la función.

**El heap (montón).** Imagina un **almacén**: pides un espacio del tamaño que necesites, te dan un **ticket** con la dirección, y guardas el ticket. Es más flexible pero más lento de gestionar.

- Sirve para datos cuyo tamaño **puede cambiar** o no se conoce al compilar: un texto que crece, una lista a la que añades elementos.
- En el stack se queda solo el **ticket** (se llama **puntero**: la dirección donde está el dato en el heap).
- **Alguien tiene que liberarlo.** Aquí es donde entra el ownership.

```text
   STACK (rápido, tamaño fijo)            HEAP (flexible)
   ┌──────────────────────┐
   │ edad = 30            │
   │ activo = true        │
   │ nombre ─ puntero ────┼──────────►  "Ana María"   (puede crecer)
   └──────────────────────┘
```

### 3. `String` y `&str`

Hay dos tipos de texto en Rust, y la diferencia está en **dónde viven** y **quién los posee**:

**`&str`**: texto **fijo** que ya existe en algún sitio, por ejemplo escrito directamente en tu código. Solo se puede leer.

```rust
let fijo: &str = "texto fijo";
```

**`String`**: texto **propio** guardado en el heap. Se puede modificar y hacer crecer. Se crea, por ejemplo, con `String::from(...)`:

```rust
let mut s = String::from("hola");
s.push_str(" mundo");   // añadir un texto
s.push('!');            // añadir un carácter
println!("{s} {}", s.len()); // .len() = longitud en bytes
```

```text
hola mundo! 11
```

Por dentro, un `String` son tres datos en el stack (el puntero al heap, la longitud y la capacidad reservada) que apuntan a los caracteres en el heap:

```text
stack (s)                         heap
┌─────────────┬─────────┬────────┐     ┌───┬───┬───┬───┐
│ puntero ────┼─────────┼────────┼───► │ h │ o │ l │ a │
│ longitud = 4│ capacidad = 4    │     └───┴───┴───┴───┘
└─────────────┴─────────┴────────┘
```

Como un `String` tiene memoria en el heap, **alguien tiene que liberarla**. Por eso las reglas de esta lección afectan a `String` y no a los números.

### 4. Las 3 reglas del ownership

1. **Cada valor tiene un dueño**: la variable que lo guarda.
2. **Solo puede haber un dueño a la vez.**
3. **Cuando el dueño sale de su ámbito, el valor se libera.**

El **ámbito** (*scope*) de una variable es la zona del código donde existe: desde que se crea hasta la `}` del bloque donde se creó. Las reglas del ámbito (bloques, funciones, recursividad) se explican desde cero en la [lección 03](../03-ambito/README.md); aquí verás qué significa para la **memoria**.

```rust
fn main() {
    {
        let dentro = String::from("temporal"); // `dentro` empieza a existir
        println!("{dentro}");
    } // ← fin del bloque: `dentro` sale de su ámbito y el texto se LIBERA aquí
    // `dentro` ya no existe a partir de aquí
}
```

```text
temporal
```

Si intentas usarla fuera:

```rust
let x = { let dentro = 5; dentro };
println!("{dentro}");
```

```text
error[E0425]: cannot find value `dentro` in this scope
help: the binding `dentro` is available in a different scope in the same function
```

Nadie escribe "libera esto": el compilador añade la liberación al final de cada ámbito, porque sabe exactamente quién es el dueño de cada valor.

### 5. Move: pasar la propiedad a otra variable

¿Qué pasa si asignas un `String` a otra variable?

```rust
let a = String::from("hola");
let b = a;
println!("{b}");
```

```text
hola
```

Lo que ocurre es un **move** (mover): **la propiedad pasa de `a` a `b`**. Solo se copian los tres datos del stack (puntero, longitud y capacidad); el texto del heap **no** se duplica. Ahora `b` es el dueño, y `a` **ya no se puede usar**:

```rust
let a = String::from("hola");
let b = a;
println!("{a}");
```

```text
error[E0382]: borrow of moved value: `a`
  |
1 |     let a = String::from("hola");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
2 |     let b = a;
  |             - value moved here
3 |     println!("{a}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
2 |     let b = a.clone();
  |              ++++++++
```

El mensaje cuenta la historia completa: dónde se creó `a`, dónde se movió (`value moved here`) y dónde intentaste usarla después (`value borrowed here after move`).

**¿Por qué Rust hace esto?** Mira lo que pasaría si `a` siguiera siendo válida:

```text
stack                          heap
a: puntero ──────┐
                 ├────────►  "hola"
b: puntero ──────┘
```

Dos variables apuntarían al mismo texto. Al terminar la función, las **dos** intentarían liberarlo: liberar la misma memoria dos veces (*double free*) es un error grave que en C provoca fallos y agujeros de seguridad. Rust lo evita de raíz: **solo puede haber un dueño**, así que `a` queda invalidada.

### 6. Move al llamar a una función

Pasar un valor a una función **también lo mueve**: el parámetro pasa a ser el nuevo dueño.

```rust
fn longitud(s: String) -> usize {
    s.len()
} // aquí `s` sale de su ámbito → el texto se libera

fn main() {
    let s = String::from("hola");
    let n = longitud(s);   // s se mueve a la función
    println!("{s} {n}");   // ❌ s ya no es dueña de nada
}
```

```text
error[E0382]: borrow of moved value: `s`
  |
3 |     let n = longitud(s);
  |                      - value moved here
4 |     println!("{s} {n}");
  |                ^ value borrowed here after move
  |
note: consider changing this parameter type in function `longitud` to borrow instead if owning the value isn't necessary
  |
1 | fn longitud(s: String) -> usize {
  |                ^^^^^^ this parameter takes ownership of the value
```

Fíjate en la nota del compilador: "considera cambiar el parámetro para **tomar prestado** en lugar de quedarte con el valor". Eso es exactamente la solución de la [lección 17](../17-borrowing/README.md).

Una función también puede **devolver** la propiedad a quien la llamó:

```rust
fn exclamar(mut s: String) -> String {
    s.push('!');
    s // la propiedad sale de la función hacia quien llamó
}

fn crear_saludo() -> String {
    String::from("hola") // crea un valor y entrega su propiedad
}

fn main() {
    let s2 = exclamar(String::from("hola"));
    println!("{s2}");
    let s3 = crear_saludo();
    println!("{s3}");
}
```

```text
hola!
hola
```

Pasar un valor y devolverlo cada vez para seguir usándolo sería muy incómodo. Para eso existen las **referencias** (`&`), que permiten **prestar** un valor sin entregarlo: lección 17.

### 7. Clone: hacer una copia de verdad

Si necesitas **dos** textos independientes, se usa `.clone()`: crea una copia completa, **incluidos los datos del heap**. Ahora hay dos dueños de **dos** valores distintos:

```rust
let s = String::from("hola!");
let c = s.clone();
println!("{s} {c}"); // las dos siguen siendo válidas
```

```text
hola! hola!
```

Son independientes: cambiar una no afecta a la otra.

```rust
let c = String::from("hola!");
let mut d = c.clone();
d.push_str("!!");
println!("{c} {d}");
```

```text
hola! hola!!!
```

`.clone()` es **explícito a propósito**: copiar datos del heap cuesta tiempo y memoria, así que Rust nunca lo hace a escondidas. Cuando ves `.clone()` en el código, sabes que ahí se duplican datos.

### 8. Copy: tipos que se copian solos

¿Por qué esto sí funciona?

```rust
let x = 5;
let y = x;
println!("{x} {y}");
```

```text
5 5
```

Porque los tipos **simples y de tamaño fijo** que viven enteros en el stack se **copian** en vez de moverse. Copiar 4 bytes es tan barato como moverlos, y no hay heap que liberar dos veces, así que no hay ningún riesgo.

Estos tipos se llaman **`Copy`**:

| Son `Copy` | No son `Copy` |
|---|---|
| Enteros (`i32`, `u8`...), decimales (`f64`), `bool`, `char` | `String` |
| Tuplas y arrays formados solo por tipos `Copy`: `(1, true)`, `[0; 3]` | `Vec` (lección 20) |
| `&str` (es solo una referencia a un texto, no lo posee) | Cualquier tipo que tenga datos en el heap |

```rust
let t = (1, true);
let t2 = t;
println!("{:?} {:?}", t, t2); // las dos válidas
```

```text
(1, true) (1, true)
```

**Regla práctica:** si el tipo tiene datos en el heap, se **mueve**; si todo cabe en el stack, se **copia**.

### 9. Drop: cuándo se libera la memoria

**Drop** es el momento en que se libera un valor. Rust lo hace automáticamente cuando el dueño sale de su ámbito, siguiendo dos reglas:

- se libera al llegar a la `}` del bloque donde se creó el dueño;
- dentro de un mismo bloque, en **orden inverso** a la creación: el último que se creó es el primero que se libera (como una pila de platos).

También puedes liberar algo **antes de tiempo** con `drop(valor)`.

Para **ver** cuándo ocurre, el código de la lección crea un tipo que imprime un mensaje al liberarse. Cómo se define (`struct`, `impl Drop`) se explica en las lecciones [18](../18-structs/README.md) y [21](../21-errores/README.md); fíjate solo en el orden de los mensajes:

```rust
struct Ruidoso(&'static str);
impl Drop for Ruidoso {
    fn drop(&mut self) { println!("adiós, {}", self.0); }
}

fn main() {
    let _a = Ruidoso("a");
    {
        let _b = Ruidoso("b");
        println!("fin del bloque");
    }                       // ← aquí se libera b
    let c = Ruidoso("c");
    drop(c);                // ← liberado a mano, antes de tiempo
    let _d = Ruidoso("d");
    println!("fin de main");
}                           // ← aquí se liberan d y a (orden inverso)
```

```text
fin del bloque
adiós, b
adiós, c
fin de main
adiós, d
adiós, a
```

(El `_` delante de `_a`, `_b`, `_d` indica que la variable no se usa en el código, y evita un aviso del compilador.)

Este mismo mecanismo no solo libera memoria: también **cierra archivos**, **cierra conexiones de red** y **suelta candados** automáticamente al salir del ámbito. Se llama **RAII**, y es la razón por la que en Rust casi nunca escribirás código de limpieza.

### 10. Sacar un valor de una lista

En una lista (`Vec`, lección 20) no puedes **mover** un elemento hacia fuera con su posición, porque dejaría un hueco vacío en la lista:

```rust
let v = vec![String::from("x"), String::from("y")];
let p = v[0];
```

```text
error[E0507]: cannot move out of index of `Vec<String>`
help: consider borrowing here
  |     let p = &v[0];
help: consider cloning the value if the performance cost is acceptable
  |     let p = v[0].clone();
```

Las opciones:

```rust
let mut v = vec![String::from("x"), String::from("y")];

let p = v.remove(0);          // lo saca y desplaza el resto: v queda ["y"]
let r = v[0].clone();         // copia el valor; la lista no cambia

let mut w = vec![String::from("a")];
let q = std::mem::take(&mut w[0]); // lo saca y deja un texto vacío en su lugar
println!("{q} {:?}", w);
```

```text
a [""]
```

La opción más habitual es la que sugiere el compilador en primer lugar: **tomarlo prestado** con `&v[0]`, sin sacarlo. Lo verás en la lección 17.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p ownership` y compara lo que sale con el código.

| Nivel | Funciones | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Move, `clone()` y tipos `Copy` (secciones 5, 7 y 8) |
| 🟡 Intermedio | `tomar()`, `tomar_y_devolver()`, `crear()` | Pasar valores a funciones los mueve; devolver la propiedad (sección 6) |
| 🔴 Avanzado | `Ruidoso`, `avanzado()`, `sacar_primero()` | Orden real de `drop`; sacar valores de un `Vec` (secciones 9 y 10) |

**Del código que se explica más adelante:** `struct Ruidoso(&'static str)` crea un tipo propio que guarda un texto ([lección 18](../18-structs/README.md)); `impl Drop for Ruidoso` le añade el comportamiento "imprime un mensaje al liberarse" ([lección 21](../21-errores/README.md), traits); `.into()` en `main` convierte `"x"` en `String`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `borrow of moved value` | Usar una variable después de moverla (a otra variable o a una función) | Prestarla con `&` (lección 17) o, si necesitas dos copias, `.clone()` |
| `cannot find value ... in this scope` | Usar una variable fuera del bloque donde se creó | Declararla en el bloque exterior |
| `cannot move out of index of Vec` | Mover un elemento de una lista con `v[i]` | `&v[i]`, `v[i].clone()`, `v.remove(i)` o `std::mem::take` |

**Un consejo:** cuando el compilador se queje de un *move*, la tentación es añadir `.clone()` en todas partes. Funciona, pero copia datos sin necesidad. Casi siempre la solución correcta es **prestar** el valor (lección 17).

## Cómo funciona Rust por dentro

**Mover es barato.** `let b = a;` con un `String` copia solo 24 bytes del stack (puntero, longitud y capacidad), da igual que el texto tenga 4 caracteres o 4 millones. El texto del heap no se toca.

**Las comprobaciones son al compilar.** Saber quién es el dueño de cada valor y dónde liberarlo lo calcula el compilador. Al ejecutar no hay ningún contador ni proceso de limpieza: el programa resultante libera la memoria en el punto exacto, igual que si lo hubieras escrito a mano en C, pero sin posibilidad de equivocarte.

**Qué errores elimina.** Las reglas del ownership hacen imposibles, en código Rust normal, tres errores clásicos de C y C++: usar memoria ya liberada (*use after free*), liberarla dos veces (*double free*) y olvidarse de liberarla (fuga de memoria, salvo casos muy concretos).

**Un tipo con `Drop` no puede ser `Copy`.** Si un tipo necesita hacer algo al liberarse (liberar heap, cerrar un archivo), copiarlo bit a bit crearía dos dueños del mismo recurso. Por eso Rust no permite que un tipo sea las dos cosas.

## Resumen

- La memoria hay que liberarla; Rust lo hace **automáticamente** y **sin coste**, gracias al ownership.
- **Stack**: rápido, datos de tamaño fijo, se libera solo. **Heap**: flexible, para datos que crecen (`String`, `Vec`).
- **`&str`**: texto fijo de solo lectura. **`String`**: texto propio en el heap, modificable.
- **Reglas**: cada valor tiene **un** dueño; se libera cuando el dueño sale de su ámbito.
- **Move**: asignar o pasar a una función un `String` **transfiere** la propiedad; la variable original deja de ser válida.
- **`.clone()`**: copia completa e independiente (cuesta, por eso es explícita).
- **`Copy`**: los tipos simples (números, `bool`, `char`) se copian solos.
- **Drop**: la liberación ocurre al final del ámbito, en orden inverso; `drop(x)` la adelanta.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Ownership (propiedad)](../../glosario/16-ownership/ownership-propiedad.md) · [Ámbito (scope)](../../glosario/16-ownership/ambito-scope.md) · [Move (mover)](../../glosario/16-ownership/move-mover.md) · [Copy](../../glosario/16-ownership/copy.md) · [Clone](../../glosario/16-ownership/clone.md) · [Drop](../../glosario/16-ownership/drop.md) · [Stack (pila)](../../glosario/16-ownership/stack-pila.md) · [Heap (montón)](../../glosario/16-ownership/heap-monton.md) · [String vs &str](../../glosario/16-ownership/string-vs-str.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 15 · match, patrones y let else](../15-match-patrones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [17 · Referencias y borrowing →](../17-borrowing/README.md)
<!-- /nav -->
