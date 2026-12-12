# 35 · Smart pointers

> Rust Book: capítulo 15 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p smart-pointers` · Tests: `cargo test -p smart-pointers`

<!-- nav -->
[← 34 · JSON con serde](../34-json/README.md) · [Índice](../../README.md#hoja-de-ruta) · [36 · Concurrencia: hilos, canales y Mutex →](../36-concurrencia/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **puntero** y qué tiene de "inteligente" un **smart pointer**;
- **`Box<T>`**: guardar un valor en el heap, y por qué lo necesitan los tipos recursivos;
- **`Drop`**: código que se ejecuta solo cuando un valor muere;
- **`Rc<T>`**: un valor con **varios dueños**, y cómo cuenta cuántos hay;
- **`RefCell<T>`**: modificar algo compartido, con las reglas de préstamo comprobadas al ejecutar;
- **`Rc<RefCell<T>>`**: varios dueños que además pueden modificar;
- **`Weak<T>`**: una referencia que no mantiene vivo el valor, para evitar ciclos;
- cuál usar en cada caso.

Conviene haber leído las lecciones [16](../16-ownership/README.md) (ownership, stack y heap, `drop`), [17](../17-borrowing/README.md) (las reglas de préstamo) y [27](../27-dyn-derive-traits-estandar/README.md) (traits, `Box<dyn Trait>`).

---

## Conceptos desde cero

### 1. Qué es un puntero

Un **puntero** es un valor que guarda **la dirección de memoria** donde está otro valor. No es el dato: es "dónde encontrarlo".

**Analogía:** una dirección postal escrita en un papel. El papel es pequeño (el puntero) y te dice dónde está la casa (el dato). Puedes pasar el papel de mano en mano sin mover la casa.

Ya conoces uno: la **referencia** `&x` de la lección 17 es un puntero, con las reglas de préstamo de Rust encima.

Un **smart pointer** (puntero inteligente) es un puntero que además **hace cosas por su cuenta**: es dueño del dato, lo libera cuando ya no se usa, cuenta cuántos lo usan, comprueba reglas... Sin saberlo, ya usas dos: **`String`** y **`Vec`** son smart pointers. Guardan sus datos en el heap y los liberan solos al salir del bloque.

Esta lección presenta los smart pointers de la librería estándar que resuelven problemas concretos.

### 2. `Box<T>`: un valor en el heap

`Box::new(valor)` guarda el valor en el **heap** (la memoria grande, lección 16) y te da un puntero a él. El `Box` es el **dueño**: cuando muere, libera el valor.

```rust
let numero = Box::new(5);
println!("{}", numero);       // se usa casi como si fuera el 5
println!("{}", *numero + 1);  // * para llegar al valor de dentro
```

```text
5
6
```

`*numero` significa "el valor al que apunta `numero`", igual que con las referencias.

Para un número no tiene sentido (es más rápido en el stack). `Box` se usa en tres casos:

1. **Tipos recursivos** (sección 3).
2. **`Box<dyn Trait>`**, para guardar tipos distintos en una lista (lección 27, sección 1).
3. **Valores muy grandes** que no quieres copiar al moverlos: mover un `Box` solo mueve el puntero.

### 3. Tipos recursivos: por qué necesitan `Box`

Una **lista enlazada** es una cadena de nodos: cada nodo tiene un valor y **otra lista** con el resto. Un tipo que se contiene a sí mismo se llama **recursivo**. Escrito directamente:

```rust
enum Lista {
    Nodo(i32, Lista),
    Fin,
}
```

```text
error[E0072]: recursive type `Lista` has infinite size
 --> src/main.rs:1:1
  |
1 | enum Lista {
  | ^^^^^^^^^^
2 |     Nodo(i32, Lista),
  |               ----- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Nodo(i32, Box<Lista>),
  |               ++++     +
```

"Tiene tamaño infinito". Rust necesita saber **cuánto ocupa** cada tipo al compilar. Para calcular cuánto ocupa una `Lista`, tiene que saber cuánto ocupa la `Lista` de dentro, que contiene otra `Lista`... y así sin fin. Es como una caja que contiene una caja igual de grande.

La solución que propone el compilador: guardar la lista de dentro en un `Box`. Un `Box` **siempre ocupa lo mismo** (lo que ocupa una dirección de memoria), da igual lo que haya al otro lado:

```rust
#[derive(Debug)]
enum Lista {
    Nodo(i32, Box<Lista>),
    Fin,
}

let lista = Lista::Nodo(1, Box::new(Lista::Nodo(2, Box::new(Lista::Fin))));
println!("{:?}", lista);
```

```text
Nodo(1, Nodo(2, Fin))
```

Ahora es una caja que contiene **una nota con la dirección** de la siguiente caja. Los árboles (cada nodo tiene hijos) y las expresiones de un lenguaje (`(1 + 2) * 3`) se construyen igual.

### 4. `Drop`: código que se ejecuta al morir

Lo que hace "inteligente" a un smart pointer es en gran parte el trait **`Drop`**: un método que Rust llama **automáticamente** cuando un valor sale de su bloque. Ahí se libera la memoria (o se cierra un archivo, una conexión...).

Puedes implementarlo en tus tipos para verlo:

```rust
struct Ruidoso(&'static str);

impl Drop for Ruidoso {
    fn drop(&mut self) {
        println!("adiós, {}", self.0);
    }
}

fn main() {
    {
        let _a = Ruidoso("a");
        let _b = Ruidoso("b");
        println!("fin del bloque");
    }   // ← aquí mueren _b y _a
}
```

```text
fin del bloque
adiós, b
adiós, a
```

- Nadie llama a `drop`: lo hace Rust al cerrar la llave.
- Mueren **en orden inverso** al de creación: el último en llegar es el primero en irse.

Esto es lo que en la lección 16 se llamaba "liberar la memoria al salir del bloque": `Box`, `String` y `Vec` implementan `Drop` para liberar su parte del heap.

### 5. El problema: varios dueños

La regla de la lección 16 dice que **cada valor tiene un solo dueño**. Casi siempre es lo que quieres, pero a veces un dato pertenece de verdad a varios. Por ejemplo, dos equipos con el mismo entrenador:

```rust
struct Equipo { nombre: String, entrenador: String }

let entrenador = String::from("Luis");
let a = Equipo { nombre: "Infantil".into(), entrenador: entrenador };
let b = Equipo { nombre: "Juvenil".into(), entrenador: entrenador };   // ❌
```

```text
error[E0382]: use of moved value: `entrenador`
 --> src/main.rs:5:60
  |
3 |     let entrenador = String::from("Luis");
  |         ---------- move occurs because `entrenador` has type `String`, which does not implement the `Copy` trait
4 |     let a = Equipo { nombre: "Infantil".into(), entrenador: entrenador };
  |                                                             ---------- value moved here
5 |     let b = Equipo { nombre: "Juvenil".into(), entrenador: entrenador };
  |                                                            ^^^^^^^^^^ value used here after move
```

El `String` se movió al equipo `a`, y ya no se puede dar a `b`. Opciones:

- **`.clone()`**: cada equipo tendría **su propia copia**. Si el dato es grande, o si tiene que ser **el mismo** (no dos iguales), no sirve.
- **Referencias `&`**: obligan a demostrar que el entrenador vive más que los dos equipos (lección 28). A menudo es imposible saber quién muere el último.

Hace falta que el dato se libere cuando **el último** de sus dueños deje de usarlo, sea quien sea. Eso es `Rc`.

### 6. `Rc<T>`: varios dueños

**`Rc`** (*Reference Counted*, con contador de referencias) guarda el valor en el heap junto a un **contador de dueños**:

```rust
use std::rc::Rc;

#[derive(Debug)]
struct Equipo {
    nombre: String,
    entrenador: Rc<String>,
}

let entrenador = Rc::new(String::from("Luis"));
let a = Equipo { nombre: "Infantil".into(), entrenador: Rc::clone(&entrenador) };
let b = Equipo { nombre: "Juvenil".into(), entrenador: Rc::clone(&entrenador) };

println!("{} y {} los entrena {}", a.nombre, b.nombre, a.entrenador);
println!("dueños: {}", Rc::strong_count(&entrenador));
drop(a);
println!("dueños: {}", Rc::strong_count(&entrenador));
```

```text
Infantil y Juvenil los entrena Luis
dueños: 3
dueños: 2
```

- **`Rc::new(valor)`** crea el `Rc` con el contador en 1.
- **`Rc::clone(&rc)`** crea **otro dueño**: suma 1 al contador. **No copia el `String`**: los tres apuntan al mismo "Luis" en memoria.
- Cuando un dueño muere (aquí con `drop(a)`), el contador baja 1.
- Cuando llega a **0**, el valor se libera.
- **`Rc::strong_count`** dice cuántos dueños hay ahora: `entrenador`, `a` y `b` son 3.

**Analogía:** la luz de una sala de reuniones. El primero que entra la enciende; cada persona que entra suma una; cada una que sale resta una; el último que sale la apaga. Nadie tiene que saber quién es el último: el contador lo sabe.

Se escribe `Rc::clone(&x)` en vez de `x.clone()` (las dos funcionan igual) para que al leer el código se vea que es barato: no se copian datos.

**Límites de `Rc`:**
- **Solo lectura.** Como hay varios dueños, ninguno puede modificar el valor: sería como dos personas escribiendo a la vez en la misma hoja.

  ```rust
  let lista = Rc::new(vec![1, 2, 3]);
  lista.push(4);   // ❌
  ```

  ```text
  error[E0596]: cannot borrow data in an `Rc` as mutable
  ```

- **Solo un hilo.** El contador no está preparado para que dos hilos lo cambien a la vez. Para hilos existe `Arc` ([lección 36](../36-concurrencia/README.md)).

### 7. `RefCell<T>`: modificar a través de un préstamo compartido

Las reglas de préstamo de la lección 17 son: **o muchos lectores (`&`), o un único escritor (`&mut`)**, nunca las dos cosas a la vez. Normalmente el compilador lo comprueba al compilar.

Pero a veces el compilador no puede demostrarlo, aunque tú sepas que es correcto. **`RefCell`** mueve esa comprobación **al momento de ejecutar**: sigue las mismas reglas, pero las comprueba mientras el programa corre.

```rust
use std::cell::RefCell;

let contador = RefCell::new(0);       // sin mut
*contador.borrow_mut() += 1;
*contador.borrow_mut() += 1;
println!("contador = {}", contador.borrow());
```

```text
contador = 2
```

- **`.borrow()`** → un préstamo para **leer** (como `&`).
- **`.borrow_mut()`** → un préstamo para **modificar** (como `&mut`).
- `contador` no es `mut` y aun así se modifica. Por eso a esto se le llama **mutabilidad interior**: el exterior parece inmutable, pero el interior se puede cambiar.

**Si rompes la regla, hay panic** (en vez de error de compilación):

```rust
let c = RefCell::new(vec![1]);
let a = c.borrow_mut();
let b = c.borrow_mut();   // ❌ ya hay un escritor
```

```text
thread 'main' panicked at src/main.rs:5:15:
RefCell already borrowed
```

Es el precio: un error que antes se detectaba al compilar, ahora se detecta al ejecutar. Por eso `RefCell` se usa solo cuando hace falta. Para no hacer panic existe `try_borrow_mut()`, que devuelve un `Result`.

### 8. `Rc<RefCell<T>>`: varios dueños que pueden modificar

`Rc` da varios dueños pero solo lectura; `RefCell` da modificación a través de un préstamo compartido. **Juntos** permiten que varios dueños modifiquen el mismo valor:

```rust
let carrito = Rc::new(RefCell::new(Vec::<String>::new()));

let ana = Rc::clone(&carrito);
let luis = Rc::clone(&carrito);

ana.borrow_mut().push("pan".into());
luis.borrow_mut().push("leche".into());

println!("carrito: {:?}", carrito.borrow());
```

```text
carrito: ["pan", "leche"]
```

Ana y Luis comparten **el mismo** carrito: lo que añade uno lo ve el otro. Se lee de fuera hacia dentro: un `Rc` (compartido) de un `RefCell` (modificable) de un `Vec<String>`.

Es lo más parecido a un objeto normal de JavaScript, que cualquiera con una referencia puede modificar. En Rust hay que pedirlo explícitamente, y se nota en el tipo.

### 9. `Weak<T>`: una referencia que no mantiene vivo

`Rc` tiene un peligro: si **A** tiene un `Rc` a **B** y **B** tiene un `Rc` a **A**, los contadores nunca llegan a 0 y ninguno se libera. Es una **fuga de memoria** (memoria que nadie usa y nunca se libera).

Pasa en estructuras con enlaces en los dos sentidos: un árbol donde el padre conoce a sus hijos y cada hijo conoce a su padre.

**`Weak`** (débil) es una referencia a un `Rc` que **no cuenta como dueño**: no impide que el valor se libere. Para usarla hay que **preguntar si el valor sigue vivo** con `upgrade()`, que devuelve un `Option`:

```rust
use std::rc::{Rc, Weak};

let debil: Weak<String>;
{
    let fuerte = Rc::new(String::from("dato"));
    debil = Rc::downgrade(&fuerte);        // crear una Weak a partir de un Rc
    println!("dentro: {:?}", debil.upgrade());
}   // ← el único dueño muere: el dato se libera aunque exista la Weak
println!("fuera: {:?}", debil.upgrade());
```

```text
dentro: Some("dato")
fuera: None
```

**Regla para los árboles:** los enlaces "hacia abajo" (padre → hijos) son `Rc`, porque el padre es dueño de sus hijos. Los enlaces "hacia arriba" (hijo → padre) son `Weak`, porque un hijo no debe mantener vivo a su padre.

### 10. Cuál usar

| Necesito... | Usa |
|---|---|
| un valor en el heap con un solo dueño (tipo recursivo, `dyn Trait`) | `Box<T>` |
| varios dueños, solo lectura, un hilo | `Rc<T>` |
| modificar algo a través de un préstamo compartido, un hilo | `RefCell<T>` |
| varios dueños que modifican, un hilo | `Rc<RefCell<T>>` |
| un enlace que no mantenga vivo el valor (evitar ciclos) | `Weak<T>` |
| varios dueños entre hilos | `Arc<T>` ([lección 36](../36-concurrencia/README.md)) |
| varios dueños que modifican, entre hilos | `Arc<Mutex<T>>` ([lección 36](../36-concurrencia/README.md)) |

**Regla práctica:** empieza sin ninguno (valores normales y referencias). Usa estos tipos solo cuando el compilador te demuestre que hace falta. En una API web con Axum o Loco verás sobre todo `Arc`, para compartir la configuración y la conexión a la base de datos entre peticiones.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p smart-pointers`:

```text
── básico ──
box = 5, +1 = 6
Nodo(1, Nodo(2, Nodo(3, Fin))) → suma 6
── intermedio ──
dueños: 1
dueños: 3 (config compartida)
dueños: 2 (config compartida)
len a través de Deref: 4
── avanzado ──
historial: ["evento 1", "evento 2"]
¿segundo borrow_mut posible? false
padre de la hoja: Some(1)
raíz: fuertes=1 débiles=1
hijos de la raíz: [2]
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `Lista`, `basico()` | `Box` y una lista enlazada recursiva con un método `suma` (secciones 2–3) |
| 🟡 Intermedio | `intermedio()`, `MiBox` | `Rc` y `strong_count`; el trait `Deref` (sección 6) |
| 🔴 Avanzado | `avanzado()`, `NodoArbol` | `Rc<RefCell<...>>`, `try_borrow_mut`, un árbol con `Weak` hacia el padre (secciones 7–9) |

**Del código, lo que no se ha explicado arriba:**
- `Lista::suma` es **recursiva**: la suma de un nodo es su valor más la suma del resto, hasta llegar a `Fin`, que suma 0.
- `use Lista::{Fin, Nodo};` trae las variantes al ámbito para escribir `Nodo(...)` en vez de `Lista::Nodo(...)`.
- **`Deref`** es el trait que permite usar `*` y que hace que `mi.len()` funcione aunque `mi` sea un `MiBox<String>`: Rust convierte `&MiBox<String>` en `&String` automáticamente. Por eso un `Box<String>`, un `Rc<String>` o un `String` se usan casi igual.
- `let _guardia = historial.borrow_mut();`: el préstamo dura mientras exista `_guardia`. `drop(_guardia)` lo termina antes de acabar el bloque.
- En `NodoArbol`, `padre` es `RefCell<Weak<...>>` (se asigna después de crear el nodo) e `hijos` es `RefCell<Vec<Rc<...>>>` (se añaden hijos más tarde).
- `raíz: fuertes=1 débiles=1`: la raíz tiene un dueño (la variable `raiz`) y una referencia débil (la de su hijo). El test `weak_no_mantiene_vivo` comprueba que, al morir la raíz, el hijo ya no la ve.

## Si vienes de JS

En JavaScript **todo objeto se comparte por referencia** y el recolector de basura lo libera cuando nadie lo usa. Es, en la práctica, como si todo fuera un `Rc<RefCell<...>>` automático: cualquiera con una referencia puede modificarlo.

| JS | Rust |
|---|---|
| `const a = obj; const b = obj;` (los dos ven el mismo) | `Rc::clone(&rc)` |
| `a.lista.push(x)` desde cualquier sitio | `rc.borrow_mut().push(x)` con `Rc<RefCell<...>>` |
| el recolector de basura libera | el contador llega a 0, o `Drop` al salir del bloque |
| `WeakRef` | `Weak` |

La diferencia es que en Rust compartir y modificar **se ve en el tipo**, y solo lo pagas donde lo usas.

## Errores comunes

| Error | Causa | Solución |
|---|---|---|
| `E0072: recursive type ... has infinite size` | Un tipo se contiene a sí mismo | Envolver en `Box<...>` |
| `E0382: use of moved value` con un dato que deben tener varios | Un solo dueño | `Rc` (o `clone` si basta con copias) |
| `E0596: cannot borrow data in an Rc as mutable` | Modificar algo dentro de un `Rc` | `Rc<RefCell<T>>` |
| Panic `RefCell already borrowed` | Dos `borrow_mut()` a la vez, o `borrow()` y `borrow_mut()` | Terminar el primer préstamo antes (bloque o `drop`), o `try_borrow_mut` |
| `Rc<...> cannot be sent between threads safely` | Usar `Rc` con hilos | `Arc` (lección 36) |
| La memoria crece y nunca se libera | Ciclo de `Rc` | Usar `Weak` en uno de los dos sentidos |

## Cómo funciona Rust por dentro

**Un smart pointer es un struct con `Deref` y `Drop`.** `Deref` permite usar `*` y llamar a los métodos del valor de dentro; `Drop` libera el recurso al salir del bloque. No hay nada mágico: puedes escribir los tuyos, como `MiBox` en el código.

**`Box` no tiene coste extra.** Es solo la dirección de memoria (8 bytes en un ordenador de 64 bits). Crear uno reserva memoria en el heap; usarlo es seguir la dirección.

**`Rc` guarda dos contadores** junto al valor: los dueños (*strong*) y las referencias débiles (*weak*). `Rc::clone` suma 1 sin copiar nada. Cuando *strong* llega a 0, el valor se libera; el espacio de los contadores se libera cuando también *weak* llega a 0.

**`RefCell` lleva su propio contador de préstamos.** Cada `borrow()` suma un lector; `borrow_mut()` comprueba que no haya nadie y marca un escritor. Al terminar el préstamo, se descuenta. Es una comprobación muy barata, pero ocurre al ejecutar.

**Fugas "seguras".** Un ciclo de `Rc` es una fuga de memoria, pero no corrompe nada ni causa comportamientos extraños: la memoria simplemente no se recupera. Por eso Rust lo considera seguro, aunque sea un bug.

## Resumen

- Un **puntero** guarda la dirección de otro valor; un **smart pointer** además es su dueño y hace trabajo extra (liberar, contar, comprobar). `String` y `Vec` son smart pointers.
- **`Box<T>`**: un valor en el heap con un dueño. Imprescindible para **tipos recursivos** y `dyn Trait`.
- **`Drop`**: código que Rust ejecuta solo al morir un valor, en orden inverso de creación.
- **`Rc<T>`**: varios dueños; `Rc::clone` suma uno, sin copiar; al llegar a 0 se libera. Solo lectura y un hilo.
- **`RefCell<T>`**: modificar a través de un préstamo compartido; las reglas se comprueban al ejecutar (panic si se rompen).
- **`Rc<RefCell<T>>`**: varios dueños que modifican.
- **`Weak<T>`**: no mantiene vivo el valor; `upgrade()` devuelve `Option`. Evita ciclos.
- Úsalos solo cuando hagan falta; para hilos, `Arc` y `Mutex`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Smart pointer](../../glosario/35-smart-pointers/smart-pointer.md) · [Rc](../../glosario/35-smart-pointers/rc.md) · [Arc](../../glosario/35-smart-pointers/arc.md) · [RefCell](../../glosario/35-smart-pointers/refcell.md) · [Mutabilidad interior](../../glosario/35-smart-pointers/mutabilidad-interior.md) · [Contador de referencias](../../glosario/35-smart-pointers/contador-de-referencias.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 34 · JSON con serde](../34-json/README.md) · [Índice](../../README.md#hoja-de-ruta) · [36 · Concurrencia: hilos, canales y Mutex →](../36-concurrencia/README.md)
<!-- /nav -->
