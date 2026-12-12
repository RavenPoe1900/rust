# 36 · Concurrencia: hilos, canales y Mutex

> Rust Book: capítulo 16 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p concurrencia` · Tests: `cargo test -p concurrencia`

<!-- nav -->
[← 35 · Smart pointers](../35-smart-pointers/README.md) · [Índice](../../README.md#hoja-de-ruta) · [37 · Async con Tokio →](../37-async-tokio/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **hilo** y para qué sirve hacer varias cosas a la vez;
- cómo lanzar hilos con **`thread::spawn`** y esperarlos con **`join`**;
- por qué los hilos necesitan **`move`**;
- qué es una **condición de carrera** (*data race*) y cómo Rust la impide **al compilar**;
- **canales** (`mpsc`): hilos que se envían mensajes;
- **`Arc<Mutex<T>>`**: hilos que comparten y modifican un mismo dato;
- `thread::scope`: hilos que pueden usar variables prestadas;
- qué son **`Send`** y **`Sync`**.

Conviene haber leído las lecciones [16](../16-ownership/README.md) (ownership, `move`), [17](../17-borrowing/README.md) (reglas de préstamo), [29](../29-closures/README.md) (closures y `move`) y [35](../35-smart-pointers/README.md) (`Rc`, `RefCell`, `Arc`).

---

## Conceptos desde cero

### 1. Qué es un hilo

Hasta ahora todos los programas hacían **una cosa detrás de otra**, en orden. Un **hilo** (*thread*) es una línea de ejecución independiente: con varios hilos, el programa puede hacer **varias cosas a la vez**.

**Analogía:** una cocina. Con un solo cocinero (un hilo), primero corta la verdura, después pone el agua, después hace la salsa. Con tres cocineros (tres hilos), cada uno hace una tarea al mismo tiempo y la comida está antes. Pero aparecen problemas nuevos: dos cocineros no pueden usar el mismo cuchillo a la vez.

**Para qué sirve:**
- **Ir más rápido**: un ordenador moderno tiene varios núcleos (CPUs). Con un solo hilo, usas uno; con varios hilos, puedes repartir un cálculo grande entre todos.
- **No bloquearse**: mientras un hilo espera algo lento (un archivo, la red), otro sigue trabajando.

**Concurrencia y paralelismo** son dos palabras que verás a menudo:
- **Concurrencia**: tener varias tareas en marcha a la vez, aunque se vayan turnando (un cocinero que alterna entre dos ollas).
- **Paralelismo**: ejecutarlas **literalmente al mismo tiempo**, en núcleos distintos (dos cocineros).

Si vienes de Node.js: Node ejecuta tu código en **un solo hilo** y usa un *event loop* para no bloquearse. Rust te da **hilos reales del sistema operativo**, que se ejecutan en paralelo. La forma de Rust parecida a Node (async/await) es la [lección 37](../37-async-tokio/README.md).

### 2. Lanzar un hilo: `thread::spawn` y `join`

`thread::spawn` recibe una closure (lección 29) y la ejecuta **en un hilo nuevo**. Mientras tanto, el hilo principal (`main`) sigue con lo suyo:

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let h = thread::spawn(|| {
        for i in 1..=3 {
            println!("hilo: {i}");
            thread::sleep(Duration::from_millis(10));   // esperar 10 milisegundos
        }
    });

    for i in 1..=3 {
        println!("main: {i}");
        thread::sleep(Duration::from_millis(10));
    }

    h.join().unwrap();   // esperar a que el hilo termine
    println!("fin");
}
```

```text
main: 1
hilo: 1
main: 2
hilo: 2
main: 3
hilo: 3
fin
```

Los dos bucles se ejecutan **a la vez** y sus mensajes se mezclan. **El orden no está garantizado**: si lo ejecutas varias veces, puede variar. Eso es normal con hilos, y es lo primero a lo que hay que acostumbrarse.

- `thread::spawn` devuelve un **`JoinHandle`** (aquí `h`): un "resguardo" para controlar el hilo.
- **`h.join()`** hace que `main` **espere** a que ese hilo termine. Devuelve un `Result`: `Err` si el hilo hizo panic.

**¿Y sin `join`?** Cuando `main` termina, **el programa entero termina**, aunque haya hilos sin acabar:

```rust
thread::spawn(|| {
    thread::sleep(Duration::from_millis(50));
    println!("¿llego a imprimir?");
});
println!("main termina");
```

```text
main termina
```

El hilo no llegó a imprimir. Por eso casi siempre se hace `join` de los hilos que lanzas.

**Un hilo puede devolver un valor**, que se recoge con `join`:

```rust
let mut handles = Vec::new();
for id in 1..=3 {
    handles.push(thread::spawn(move || id * 10));
}
let resultados: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
println!("{:?}", resultados);
```

```text
[10, 20, 30]
```

### 3. Los hilos necesitan `move`

Si un hilo usa una variable de fuera, el compilador exige `move`:

```rust
let nombre = String::from("Ana");
let h = thread::spawn(|| {
    println!("hola, {nombre}");
});
h.join().unwrap();
```

```text
error[E0373]: closure may outlive the current function, but it borrows `nombre`, which is owned by the current function
 --> src/main.rs:4:27
  |
4 |     let h = thread::spawn(|| {
  |                           ^^ may outlive borrowed value `nombre`
5 |         println!("hola, {nombre}");
  |                          ------ `nombre` is borrowed here
  |
help: to force the closure to take ownership of `nombre` (and any other referenced variables), use the `move` keyword
  |
4 |     let h = thread::spawn(move || {
  |                           ++++
```

¿Por qué, si hay un `join` justo debajo? Porque `thread::spawn` no sabe que vas a hacer `join`. Para él, el hilo **podría seguir vivo** después de que `main` libere `nombre`, y tendría un préstamo colgando (lección 28). Con `move`, el hilo **se lleva** la variable y pasa a ser su dueño:

```rust
let nombre = String::from("Ana");
let h = thread::spawn(move || format!("hola, {nombre}"));
println!("{}", h.join().unwrap());
```

```text
hola, Ana
```

Después del `move`, `main` ya no puede usar `nombre` (lección 16). Si lo necesitas en los dos sitios, clónalo antes.

### 4. El gran peligro: las condiciones de carrera

Una **condición de carrera** (*data race*) ocurre cuando **dos hilos acceden al mismo dato a la vez y al menos uno lo modifica**. El resultado depende de quién llegue antes, y puede ser cualquier cosa.

Ejemplo clásico: dos hilos suman 1 a un contador que vale 0. Sumar 1 son en realidad tres pasos: leer el valor, sumarle 1 y guardarlo.

```text
hilo A: lee 0
hilo B: lee 0          ← lee antes de que A guarde
hilo A: guarda 1
hilo B: guarda 1       ← debería ser 2: se ha perdido una suma
```

En C, C++ o Java esto compila y funciona... casi siempre. Falla de vez en cuando, de forma imposible de reproducir: uno de los bugs más difíciles de encontrar.

**En Rust, no compila.** Si dos hilos intentan modificar la misma variable:

```rust
let mut contador = 0;
thread::scope(|s| {
    s.spawn(|| contador += 1);
    s.spawn(|| contador += 1);
});
```

```text
error[E0499]: cannot borrow `contador` as mutable more than once at a time
 --> src/main.rs:6:17
  |
5 |         s.spawn(|| contador += 1);
  |         -------------------------
  |         |       |  |
  |         |       |  first borrow occurs due to use of `contador` in closure
  |         |       first mutable borrow occurs here
  |         argument requires that `contador` is borrowed for `'1`
6 |         s.spawn(|| contador += 1);
  |                 ^^ -------- second borrow occurs due to use of `contador` in closure
  |                 |
  |                 second mutable borrow occurs here
```

Es la **misma regla de la lección 17**: un solo `&mut` a la vez. Esa regla, pensada para el código normal, resulta que impide también las condiciones de carrera entre hilos. A esto se le llama ***fearless concurrency*** (concurrencia sin miedo): si compila, no hay condiciones de carrera.

Para compartir datos entre hilos de forma correcta hay dos caminos: **enviar mensajes** (sección 5) o **compartir con un candado** (sección 6).

### 5. Canales: comunicarse con mensajes

Un **canal** es un tubo para enviar valores de un hilo a otro. Tiene dos extremos:

- el **emisor** (`tx`, de *transmitter*), que envía con `send`;
- el **receptor** (`rx`, de *receiver*), que recibe.

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    for paso in ["descargando", "procesando", "listo"] {
        tx.send(paso.to_string()).unwrap();
        thread::sleep(Duration::from_millis(10));
    }
});

for mensaje in rx {
    println!("recibido: {mensaje}");
}
```

```text
recibido: descargando
recibido: procesando
recibido: listo
```

- `mpsc::channel()` crea el canal y devuelve los dos extremos.
- `tx.send(valor)` envía un valor. El valor **se mueve** al otro hilo: el emisor ya no lo tiene, así que no hay dos hilos tocando lo mismo.
- `for mensaje in rx` recibe los mensajes en orden, **esperando** cuando no hay ninguno. El bucle termina cuando **todos los emisores han desaparecido** (aquí, cuando el hilo acaba y su `tx` muere).

**Analogía:** un buzón. Varios pueden echar cartas (emisores) y una persona las recoge (receptor). Nadie toca la misma carta a la vez: cada carta cambia de manos.

**Varios emisores:** `mpsc` significa *multiple producer, single consumer* (varios productores, un consumidor). Cada hilo recibe su propia copia del emisor con `tx.clone()`:

```rust
let (tx, rx) = mpsc::channel();
for id in 1..=3 {
    let tx = tx.clone();
    thread::spawn(move || {
        tx.send(format!("trabajador {id} terminó")).unwrap();
    });
}
drop(tx);   // ← importante

let mut todos: Vec<String> = rx.iter().collect();
todos.sort();
println!("{:?}", todos);
```

```text
["trabajador 1 terminó", "trabajador 2 terminó", "trabajador 3 terminó"]
```

**El `drop(tx)` es imprescindible.** El receptor espera hasta que no quede **ningún** emisor vivo. Los clones mueren al acabar cada hilo, pero el `tx` original sigue en `main`. Sin `drop(tx)`, `rx.iter()` esperaría para siempre y el programa se quedaría colgado.

(Se ordenan con `sort()` porque los hilos terminan en cualquier orden.)

### 6. Compartir y modificar: `Arc<Mutex<T>>`

A veces los hilos sí necesitan **modificar el mismo dato**, como el contador de la sección 4. Hacen falta dos piezas:

**1. Varios dueños entre hilos: `Arc`.** `Rc` (lección 35) no sirve, y el compilador lo impide:

```rust
let rc = Rc::new(5);
thread::spawn(move || println!("{rc}")).join().unwrap();
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
  |
  = help: within `{closure@src/main.rs:5:19: 5:26}`, the trait `Send` is not implemented for `Rc<i32>`
```

`Arc` es igual que `Rc` pero con un contador seguro entre hilos. Pero solo permite leer:

```text
error[E0596]: cannot borrow data in an `Arc` as mutable
```

**2. Modificar sin conflictos: `Mutex`.** Un **`Mutex`** (de *mutual exclusion*, exclusión mutua) es un **candado**: para tocar el dato hay que cerrarlo con **`lock()`**, y solo un hilo puede tenerlo cerrado a la vez. Los demás **esperan su turno**.

**Analogía:** el baño de un avión. Entras, echas el pestillo (lock), y nadie más entra hasta que sales. Al salir, el pestillo se abre solo.

Juntos:

```rust
use std::sync::{Arc, Mutex};

let contador = Arc::new(Mutex::new(0));
let mut handles = Vec::new();

for _ in 0..10 {
    let c = Arc::clone(&contador);         // cada hilo, su propio Arc
    handles.push(thread::spawn(move || {
        let mut valor = c.lock().unwrap(); // cerrar el candado
        *valor += 1;
    }));                                    // ← el candado se abre solo aquí
}

for h in handles {
    h.join().unwrap();
}
println!("total: {}", *contador.lock().unwrap());
```

```text
total: 10
```

- `Arc::new(Mutex::new(0))`: un 0, protegido por un candado, con varios dueños. Se lee de fuera hacia dentro, igual que `Rc<RefCell<T>>` en la lección 35 (es su versión para hilos).
- **`c.lock()`** espera a que el candado esté libre, lo cierra y devuelve un **guardián** (`MutexGuard`) para usar el dato. Devuelve un `Result` porque falla si otro hilo hizo panic con el candado cerrado.
- **El candado se abre solo** cuando el guardián muere, al final de su bloque (`Drop`, lección 35). Es imposible olvidarse de abrirlo.
- **No se puede tocar el dato sin el candado**: el `0` está *dentro* del `Mutex`, y la única forma de llegar a él es `lock()`. En otros lenguajes el candado y el dato van por separado, y es fácil olvidarse de usarlo.

**Cuidado con los bloqueos mutuos** (*deadlocks*): si el hilo A tiene el candado 1 y espera el 2, y el hilo B tiene el 2 y espera el 1, los dos esperan para siempre. Rust **no** evita esto. La regla para evitarlo es cerrar los candados siempre en el mismo orden, y tenerlos cerrados el menor tiempo posible.

### 7. `thread::scope`: hilos que pueden tomar prestado

`thread::spawn` exige `move` porque el hilo podría vivir más que las variables (sección 3). **`thread::scope`** crea un bloque que **garantiza que todos sus hilos terminan antes de salir**. Así el compilador permite que usen **préstamos** de variables locales, sin `move` ni `Arc`:

```rust
let datos = vec![1, 2, 3, 4];

thread::scope(|s| {
    s.spawn(|| println!("suma: {}", datos.iter().sum::<i32>()));
    s.spawn(|| println!("máximo: {:?}", datos.iter().max()));
});   // ← aquí se espera a los dos hilos, sin join

println!("datos sigue siendo mío: {:?}", datos);
```

```text
suma: 10
máximo: Some(4)
datos sigue siendo mío: [1, 2, 3, 4]
```

Los dos hilos **leen** `datos` a la vez (muchos lectores está permitido) y, al terminar el bloque, `main` lo sigue teniendo. Para repartir un cálculo entre hilos es la forma más cómoda.

### 8. `Send` y `Sync`: cómo lo sabe el compilador

El compilador sabe qué se puede pasar a otro hilo gracias a dos traits que **se implementan solos**, según de qué esté hecho cada tipo:

| Trait | Significa | Lo cumplen | No lo cumplen |
|---|---|---|---|
| **`Send`** | se puede **mover** a otro hilo | casi todo: `i32`, `String`, `Vec`, `Arc`, `Mutex`... | `Rc` (su contador no es seguro entre hilos) |
| **`Sync`** | se puede **compartir** (`&T`) entre varios hilos | `i32`, `String`, `Arc`, `Mutex`... | `RefCell`, `Cell` (sus comprobaciones no son seguras entre hilos) |

`thread::spawn` pide que la closure sea `Send`. Si contiene algo que no lo es (un `Rc`), no compila: lo viste en la sección 6. No tienes que implementarlos ni pensar en ellos casi nunca: son la razón por la que los errores de la sección 4 aparecen al compilar.

**Equivalencias entre un hilo y varios:**

| Un hilo | Varios hilos |
|---|---|
| `Rc<T>` | `Arc<T>` |
| `RefCell<T>` | `Mutex<T>` o `RwLock<T>` |
| `Rc<RefCell<T>>` | `Arc<Mutex<T>>` |

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p concurrencia` (el orden de las primeras líneas puede variar):

```text
── básico ──
  main sigue trabajando...
  hilo: 1
  hilo: 2
  hilo: 3
  join → resultado del hilo
  suma en otro hilo: 6
── intermedio ──
  cuadrados: [1, 4, 9, 16]
── avanzado ──
  mutex:   8000
  atómico: 8000
  suma en 4 hilos: 500000500000
  config: v1 v1
  config actualizada: v2
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | `spawn`, `join`, un hilo que devuelve un valor, `move` (secciones 2–3) |
| 🟡 Intermedio | `procesar_en_paralelo` | Varios hilos que envían resultados por un canal, y el `drop(tx)` (sección 5) |
| 🔴 Avanzado | `contador_con_mutex`, `contador_atomico`, `suma_por_partes`, `avanzado()` | `Arc<Mutex<T>>`, atómicos, `thread::scope`, `RwLock` (secciones 6–8) |

**Del código, lo que no se ha explicado arriba:**
- **Atómicos** (`AtomicUsize`): un número que se puede sumar desde varios hilos sin candado, porque la CPU tiene instrucciones especiales que hacen "leer, sumar y guardar" en un solo paso indivisible. `fetch_add(1, ...)` suma 1. Para contadores sencillos son más rápidos que un `Mutex`.
- `Ordering::Relaxed` dice cuánto debe sincronizar la operación con el resto de la memoria. Para un contador basta `Relaxed`; los otros (`Acquire`, `Release`, `SeqCst`) son para casos avanzados.
- **`RwLock`** (*read-write lock*): como un `Mutex`, pero permite **muchos lectores a la vez** (`read()`) o **un escritor** (`write()`). Útil para datos que se leen mucho y se cambian poco, como una configuración.
- `*c.lock().unwrap() += 1;`: el guardián vive solo durante esa línea, así que el candado se abre enseguida.
- `suma_por_partes` divide la lista en trozos con `chunks(tam)` y suma cada trozo en su hilo. `div_ceil` divide redondeando hacia arriba, para no dejar elementos fuera.

## Si vienes de Node.js

| Node.js | Rust |
|---|---|
| Un solo hilo + event loop | Hilos reales del sistema, en paralelo |
| `worker_threads` | `thread::spawn` |
| `worker.postMessage(x)` | `tx.send(x)` por un canal |
| No hay condiciones de carrera (un solo hilo) | Las condiciones de carrera son errores de compilación |
| `SharedArrayBuffer` + `Atomics` | `AtomicUsize` y compañía |
| `await Promise.all(...)` | `join` de todos los handles (o async, lección 37) |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `E0373: closure may outlive the current function` | `thread::spawn` sin `move` | `move \|\| ...`, o `thread::scope` |
| `E0382: borrow of moved value` después de un `spawn` | El hilo se llevó la variable | Clonarla antes del `spawn` |
| `` `Rc<...>` cannot be sent between threads safely `` | `Rc` no es `Send` | `Arc` |
| `E0596: cannot borrow data in an Arc as mutable` | Modificar dentro de un `Arc` | `Arc<Mutex<T>>` |
| `E0499` con dos hilos modificando una variable | Intento de condición de carrera | `Mutex`, atómico, o canales |
| El programa se queda colgado al leer un canal | Queda un emisor vivo | `drop(tx)` del emisor original |
| El programa se queda colgado con candados | Bloqueo mutuo (*deadlock*) | Cerrar los candados siempre en el mismo orden |
| Un hilo no llega a ejecutarse entero | `main` terminó antes | `join()` de cada hilo |

## Cómo funciona Rust por dentro

**`thread::spawn` crea un hilo del sistema operativo.** Cada hilo tiene su propia pila (*stack*) y el sistema reparte el tiempo de los núcleos entre todos. Crear un hilo cuesta algo de tiempo y memoria; para miles de tareas pequeñas se usa async (lección 37).

**`spawn` exige `F: Send + 'static`.** `Send`: todo lo que se lleva la closure se puede mover a otro hilo. `'static`: no contiene préstamos que puedan caducar (lección 28). Estas dos condiciones son las que producen los errores de las secciones 3 y 6.

**El `Mutex` envuelve el dato.** `Mutex<T>` guarda el dato dentro, y la única puerta es `lock()`, que devuelve un `MutexGuard`. Ese guardián implementa `Deref` (para usar el dato) y `Drop` (para abrir el candado). Todo con los traits de la lección 35.

**Lo que Rust no evita.** Rust garantiza que no hay condiciones de carrera ni accesos a memoria inválida. **No** evita los bloqueos mutuos, ni los errores de lógica (por ejemplo, sumar en el orden equivocado).

## Resumen

- Un **hilo** es una línea de ejecución independiente; con varios, el programa hace varias cosas a la vez. El orden entre hilos **no está garantizado**.
- **`thread::spawn(closure)`** lanza un hilo; **`join()`** espera a que termine y recoge su valor.
- Los hilos necesitan **`move`** para llevarse sus variables.
- Una **condición de carrera** (dos hilos, mismo dato, uno escribe) **no compila** en Rust.
- **Canales** (`mpsc::channel`): enviar valores de un hilo a otro con `send`; recordar `drop(tx)`.
- **`Arc<Mutex<T>>`**: varios hilos comparten y modifican; `lock()` cierra el candado y se abre solo.
- **`thread::scope`**: hilos que pueden usar préstamos, porque terminan antes de salir del bloque.
- **`Send`** (mover a otro hilo) y **`Sync`** (compartir entre hilos) los decide el compilador.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Hilo (thread)](../../glosario/36-concurrencia/hilo-thread.md) · [`join`](../../glosario/36-concurrencia/join.md) · [Canal (mpsc)](../../glosario/36-concurrencia/canal-mpsc.md) · [Mutex](../../glosario/36-concurrencia/mutex.md) · [`Send` / `Sync`](../../glosario/36-concurrencia/send-sync.md) · [Data race](../../glosario/36-concurrencia/data-race.md) · [Concurrencia vs paralelismo](../../glosario/36-concurrencia/concurrencia-vs-paralelismo.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 35 · Smart pointers](../35-smart-pointers/README.md) · [Índice](../../README.md#hoja-de-ruta) · [37 · Async con Tokio →](../37-async-tokio/README.md)
<!-- /nav -->
