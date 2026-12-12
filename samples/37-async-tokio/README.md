# 37 · Async con Tokio

> Libro de async: [rust-lang.github.io/async-book](https://rust-lang.github.io/async-book/) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p async-tokio` · Tests: `cargo test -p async-tokio`

<!-- nav -->
[← 36 · Concurrencia: hilos, canales y Mutex](../36-concurrencia/README.md) · [Índice](../../README.md#hoja-de-ruta) · [38 · API REST con Axum →](../38-api-axum/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué problema resuelve la **programación asíncrona** y en qué se diferencia de los hilos;
- **`async fn`** y **`.await`**;
- qué es un **Future** y por qué no hace nada hasta que se le hace `.await`;
- qué es un **runtime** y por qué Rust necesita uno (**Tokio**);
- hacer varias cosas a la vez con **`join!`**, **`tokio::spawn`** y `JoinSet`;
- límites de tiempo con **`timeout`** y carreras con **`select!`**;
- el error más común: **bloquear** el runtime.

Conviene haber leído las lecciones [29](../29-closures/README.md), [30](../30-iteradores/README.md) (closures, `move`, perezoso) y [36](../36-concurrencia/README.md) (hilos, canales, `Mutex`, `Arc`).

---

## Conceptos desde cero

### 1. El problema: esperar sin hacer nada

Muchos programas pasan la mayor parte del tiempo **esperando**: a que responda la base de datos, a que llegue una respuesta por la red, a que se lea un archivo. Mientras esperan, la CPU no hace nada útil.

Un servidor web recibe miles de peticiones. Cada una espera a la base de datos unos milisegundos. Opciones:

- **Atender una detrás de otra**: mientras espera a la base de datos de una petición, todas las demás hacen cola. Lentísimo.
- **Un hilo por petición** (lección 36): funciona, pero cada hilo ocupa memoria (su propia pila) y el sistema operativo tarda en cambiar entre ellos. Con 10.000 peticiones a la vez, son 10.000 hilos casi todos esperando.
- **Programación asíncrona**: unos pocos hilos atienden miles de tareas. Cuando una tarea tiene que esperar, **cede su turno** y el hilo pasa a otra que esté lista. Cuando llega la respuesta, la tarea continúa donde se quedó.

**Analogía:** un camarero en un restaurante. No se queda de pie junto a una mesa mientras en la cocina preparan el plato (eso sería un hilo bloqueado). Toma el pedido, lo pasa a la cocina y **atiende otras mesas mientras tanto**. Cuando el plato está listo, vuelve a esa mesa. Un solo camarero atiende muchas mesas.

Si vienes de JavaScript, esto ya lo conoces: es lo que hacen las Promises y `async/await` en Node.js.

### 2. `async fn` y `.await`

Una función **`async`** es una función que **puede pausarse** mientras espera algo. Dentro de ella, **`.await`** marca los puntos donde espera:

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn pedir_cafe(nombre: &str) -> String {
    println!("pido {nombre}...");
    sleep(Duration::from_millis(100)).await;   // esperar 100 ms SIN bloquear
    format!("{nombre} listo")
}

#[tokio::main]
async fn main() {
    let a = pedir_cafe("café").await;
    let b = pedir_cafe("té").await;
    println!("{a}, {b}");
}
```

```text
pido café...
pido té...
café listo, té listo
```

- **`async fn`**: se escribe igual que una función normal, con `async` delante.
- **`.await`**: "espera a que esto termine y dame el resultado". Mientras espera, el hilo puede atender otras tareas.
- **`sleep(...)`** de Tokio simula algo lento, como una consulta a la base de datos.
- **`#[tokio::main]`**: pone en marcha Tokio y permite que `main` sea `async` (sección 4).

Aquí el resultado es igual que el de código normal: primero el café, después el té. La ventaja aparece al hacer varias cosas a la vez (sección 5).

**`.await` solo se puede usar dentro de algo `async`:**

```rust
async fn saludar() -> String { String::from("hola") }

fn main() {
    let s = saludar().await;
}
```

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> src/main.rs:3:23
  |
2 | fn main() {
  | --------- this is not `async`
3 |     let s = saludar().await;
  |                       ^^^^^ only allowed inside `async` functions and blocks
```

### 3. Qué es un Future (y por qué es perezoso)

Llamar a una función `async` **no la ejecuta**. Devuelve un **Future**: un valor que representa **un trabajo que todavía no se ha hecho**. Es como el ticket que te dan al pedir en una cafetería: no es el café, es la promesa de un café.

```rust
let futuro = pedir_cafe("zumo");   // no se ejecuta nada todavía
println!("futuro creado");
let r = futuro.await;              // ahora sí
println!("{r}");
```

```text
futuro creado
pido zumo...
zumo listo
```

Fíjate: "futuro creado" sale **antes** que "pido zumo...". La función no empezó hasta el `.await`.

**Aquí Rust es distinto de JavaScript.** En JS, una Promise empieza a ejecutarse en cuanto la creas. En Rust, un Future **no hace nada hasta que alguien le hace `.await`** (es perezoso, como los iteradores de la lección 30).

Por eso olvidar el `.await` es un error típico. El compilador avisa:

```rust
async fn saludar() { println!("hola"); }

saludar();          // falta .await
println!("fin");
```

```text
warning: unused implementer of `Future` that must be used
 --> src/main.rs:4:5
  |
4 |     saludar();
  |     ^^^^^^^^^
  |
  = note: futures do nothing unless you `.await` or poll them
```

```text
fin
```

"hola" nunca se imprime. Y si usas el resultado sin `.await`, no compila, porque un Future no es el valor:

```rust
let s: String = saludar();
```

```text
error[E0308]: mismatched types
 --> src/main.rs:4:21
  |
4 |     let s: String = saludar();
  |            ------   ^^^^^^^^^ expected `String`, found future
  |
note: calling an async function returns a future
help: consider `await`ing on the `Future`
  |
4 |     let s: String = saludar().await;
  |                              ++++++
```

### 4. El runtime: Tokio

Alguien tiene que **ejecutar** los Futures: decidir cuál avanza, pausarlos cuando esperan y despertarlos cuando su espera termina. Ese "alguien" se llama **runtime** (entorno de ejecución).

JavaScript trae uno incluido (el *event loop*). **Rust no**: el lenguaje define `async` y `.await`, pero el runtime lo eliges tú, como una dependencia más. El más usado es **Tokio**, y es el que usan Axum y Loco.

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

`#[tokio::main]` encima de `async fn main` crea el runtime y ejecuta `main` dentro de él. Siguiendo con la analogía: Tokio es **el equipo de camareros** que reparte la atención entre todas las mesas. Por defecto pone un camarero (un hilo) por cada núcleo de la CPU.

Para los tests, en vez de `#[test]` se usa **`#[tokio::test]`**, que crea un runtime para cada test.

### 5. Varias cosas a la vez: `join!`

En la sección 2, el té no se pidió hasta que el café estuvo listo. Si las dos esperas son independientes, se pueden hacer **a la vez** con **`tokio::join!`**:

```rust
use std::time::Instant;

let t = Instant::now();
let a = pedir_cafe("café").await;
let b = pedir_cafe("té").await;
println!("{a}, {b} en {} ms", t.elapsed().as_millis());

let t = Instant::now();
let (a, b) = tokio::join!(pedir_cafe("café"), pedir_cafe("té"));
println!("{a}, {b} en {} ms", t.elapsed().as_millis());
```

```text
pido café...
pido té...
café listo, té listo en 202 ms
pido café...
pido té...
café listo, té listo en 101 ms
```

- Uno detrás de otro: 100 + 100 = **200 ms**.
- Con `join!`: las dos esperas se solapan: **100 ms**.

`join!` recibe varios Futures, los hace avanzar a la vez y devuelve todos los resultados juntos (en una tupla) cuando terminan todos. Es el `Promise.all` de JavaScript.

(`Instant::now()` guarda el momento actual y `t.elapsed()` dice cuánto tiempo ha pasado desde entonces.)

### 6. Tareas en segundo plano: `tokio::spawn`

**`tokio::spawn`** lanza un Future como una **tarea independiente**, que empieza a ejecutarse enseguida y puede ir en otro hilo del runtime. Es el equivalente async de `thread::spawn` (lección 36), pero muchísimo más ligero: puedes lanzar miles.

```rust
let h = tokio::spawn(async {
    sleep(Duration::from_millis(50)).await;
    42
});
println!("la tarea corre en segundo plano...");
println!("resultado: {}", h.await.unwrap());
```

```text
la tarea corre en segundo plano...
resultado: 42
```

- `async { ... }` es un **bloque async**: como una closure, pero que produce un Future.
- `tokio::spawn` devuelve un `JoinHandle`. Hacerle `.await` espera el resultado (como `join()` en hilos). Devuelve un `Result`: `Err` si la tarea hizo panic.
- Como la tarea puede ir a otro hilo, se aplican las reglas de la lección 36: hace falta `move` para llevarse variables, y lo que se lleva tiene que ser `Send`.

**Diferencia con `join!`:** `join!` hace avanzar varios Futures dentro de la tarea actual. `spawn` crea una tarea nueva, que sigue sola aunque no la esperes. Para muchas tareas a la vez existe `JoinSet` (lo verás en el código).

### 7. Límites de tiempo y carreras: `timeout` y `select!`

**`timeout`** pone un tiempo máximo a un Future. Si no termina a tiempo, se cancela y devuelve un error:

```rust
let r = tokio::time::timeout(Duration::from_millis(50), pedir_cafe("lento")).await;
println!("{:?}", r);
```

```text
pido lento...
Err(Elapsed(()))
```

El café tardaba 100 ms y el límite era 50: `Err`. Si hubiera terminado a tiempo, sería `Ok("lento listo")`. Es imprescindible al llamar a servicios externos: no quieres que una petición se quede colgada para siempre.

**`select!`** espera a **varios** Futures y se queda con **el primero que termine**. Los demás se **cancelan**:

```rust
let ganador = tokio::select! {
    r = pedir_cafe("A") => r,
    _ = sleep(Duration::from_millis(10)) => String::from("se acabó el tiempo"),
};
println!("{ganador}");
```

```text
pido A...
se acabó el tiempo
```

Cada rama es `patrón = futuro => resultado`. El `sleep` de 10 ms ganó al café de 100 ms. Es el `Promise.race` de JavaScript.

**Cancelar** un Future en Rust es simplemente dejar de hacerle `.await` y descartarlo. No sigue ejecutándose en segundo plano.

### 8. El error más común: bloquear el runtime

Una tarea async **solo cede su turno en un `.await`**. Si dentro de una función async haces algo que **bloquea** el hilo (una espera normal, un cálculo larguísimo, leer un archivo con la librería estándar), ese hilo del runtime **no puede atender nada más** mientras tanto.

```rust
async fn mala() {
    std::thread::sleep(Duration::from_millis(100));          // bloquea el hilo
}

async fn buena() {
    tokio::time::sleep(Duration::from_millis(100)).await;    // cede el turno
}

#[tokio::main(flavor = "current_thread")]   // runtime con un solo hilo, para verlo claro
async fn main() {
    let t = Instant::now();
    tokio::join!(mala(), mala());
    println!("con std::thread::sleep: {} ms", t.elapsed().as_millis());

    let t = Instant::now();
    tokio::join!(buena(), buena());
    println!("con tokio::time::sleep: {} ms", t.elapsed().as_millis());
}
```

```text
con std::thread::sleep: 200 ms
con tokio::time::sleep: 101 ms
```

Con `std::thread::sleep`, `join!` no sirve de nada: la primera tarea no suelta el hilo, así que la segunda no puede ni empezar. Es como un camarero que se queda de pie junto a una mesa esperando el plato: las demás mesas no se atienden.

**Reglas:**
- Dentro de `async`, usa las versiones de Tokio: `tokio::time::sleep`, `tokio::fs`, `tokio::net`... y los clientes async de bases de datos (sqlx, lección 39).
- Para cálculos pesados, `tokio::task::spawn_blocking(|| ...)`: los ejecuta en hilos aparte, reservados para eso.
- Si dentro de una tarea async necesitas un `Mutex` que se mantenga cerrado durante un `.await`, usa `tokio::sync::Mutex`, no el de `std`.

### 9. ¿Hilos o async?

| | Hilos (lección 36) | Async (esta lección) |
|---|---|---|
| Ideal para | **cálculos** pesados (usar todos los núcleos) | **esperas**: red, base de datos, archivos |
| Coste de cada uno | alto (memoria, cambio de contexto) | muy bajo: puedes tener cientos de miles |
| Quién reparte el turno | el sistema operativo, en cualquier momento | la propia tarea, en cada `.await` |
| Se lanza con | `thread::spawn` | `tokio::spawn` |

Un servidor web es casi todo esperas, así que **Axum y Loco son async**. Todo lo que verás a partir de la lección 38 (handlers, consultas a la base de datos) es `async fn` con `.await`.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p async-tokio` (los milisegundos varían un poco):

```text
── básico ──
  usuario#1
── intermedio ──
  secuencial: usuario#1, usuario#2 en 102.088091ms
  join!:      usuario#1, usuario#2 en 50.475402ms
  spawn → usuario#3
  JoinSet: ["usuario#10", "usuario#11", "usuario#12", "usuario#13", "usuario#14"]
── avanzado ──
  timeout:  Err("timeout")
  select!:  rápido
  pipeline: 5050
  contador: 20
```

| Nivel | Dónde | Qué verás |
|---|---|---|
| 🟢 Básico | `buscar_usuario`, `basico()` | `async fn`, `.await`, un Future que no hace nada hasta el `.await` (secciones 2–3) |
| 🟡 Intermedio | `intermedio()` | Secuencial frente a `join!`, `tokio::spawn`, `JoinSet` (secciones 5–6) |
| 🔴 Avanzado | `con_timeout`, `el_mas_rapido`, `pipeline`, `contador_compartido` | `timeout`, `select!`, canal async, `tokio::sync::Mutex` (secciones 7–8) |

**Del código, lo que no se ha explicado arriba:**
- **`JoinSet`**: un grupo de tareas lanzadas con `set.spawn(...)`. `set.join_all().await` espera a todas y devuelve sus resultados (en el orden en que terminan; por eso se ordenan con `sort`).
- `timeout(...).await.map_err(|_| "timeout")` convierte el error de `timeout` en un texto propio.
- **Canal async** (`tokio::sync::mpsc::channel(8)`): como el de la lección 36, pero `send` y `recv` llevan `.await`. El `8` es la **capacidad**: si hay 8 mensajes sin leer, `send` espera a que se lean. Esto evita que un productor rápido llene la memoria (se llama *backpressure*).
- `while let Some(v) = rx.recv().await` recibe hasta que el canal se cierra (cuando el emisor muere al acabar su tarea).
- **`tokio::sync::Mutex`**: su `lock()` lleva `.await` (espera sin bloquear el hilo) y se puede mantener cerrado durante otro `.await`. El `Mutex` de `std` no debe mantenerse cerrado a través de un `.await`.
- `#[tokio::test]`: la versión de `#[test]` para funciones async.

## Si vienes de Node.js

| Node.js | Rust + Tokio |
|---|---|
| `async function f()` | `async fn f()` |
| `await promesa` | `futuro.await` (el `.await` va detrás) |
| Una Promise empieza al crearse | Un Future empieza con `.await` (o `spawn`) |
| El event loop viene incluido | El runtime es una dependencia: Tokio |
| Un solo hilo | Varios hilos (uno por núcleo) |
| `Promise.all([a, b])` | `tokio::join!(a, b)` |
| `Promise.race([a, b])` | `tokio::select! { ... }` |
| `setTimeout` / `await sleep(ms)` | `tokio::time::sleep(...).await` |
| Lanzar una promesa sin `await` | `tokio::spawn(async { ... })` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `E0728: await is only allowed inside async functions` | `.await` en una función normal | Hacerla `async fn` |
| `expected String, found future` | Falta el `.await` | Añadir `.await` |
| Aviso `futures do nothing unless you .await` | Llamar a una `async fn` sin `.await` | Añadir `.await`, o `tokio::spawn` |
| `main function is not allowed to be async` | `async fn main` sin runtime | `#[tokio::main]` |
| Todo va lento aunque uses `join!` | Algo bloquea el hilo (`std::thread::sleep`, cálculo largo) | Versiones de Tokio, o `spawn_blocking` |
| `future cannot be sent between threads safely` en `tokio::spawn` | La tarea lleva algo que no es `Send` (`Rc`, un `MutexGuard` de std durante un `.await`) | `Arc`, `tokio::sync::Mutex`, o soltar el guard antes del `.await` |

## Cómo funciona Rust por dentro

**Una `async fn` se convierte en una máquina de estados.** El compilador transforma la función en un struct (el Future) que guarda las variables vivas y en qué `.await` va. Cada `.await` es un estado. No hay un hilo ni una pila por tarea: una tarea ocupa lo justo para sus variables, por eso puede haber millones.

**`poll`: preguntar "¿ya terminaste?".** Un Future tiene un único método, `poll`. El runtime lo llama, y el Future avanza hasta el siguiente `.await` y responde `Pending` (todavía no) o `Ready(valor)` (terminado). Si responde `Pending`, deja apuntado cómo **despertarlo** cuando su espera termine (un temporizador, datos en un socket).

**Qué hace Tokio.** Un *executor* (unos hilos que llaman a `poll` de las tareas listas) y un *reactor* (que vigila sockets y temporizadores con el sistema operativo y despierta a las tareas cuando les llega algo). Si un hilo se queda sin trabajo, "roba" tareas de otro (*work stealing*).

**Por qué `Send` otra vez.** Entre un `.await` y el siguiente, una tarea lanzada con `tokio::spawn` puede continuar en **otro hilo**. Por eso todo lo que vive a través de un `.await` debe ser `Send` (lección 36).

## Resumen

- **Async** sirve para **esperar** (red, base de datos, archivos) sin bloquear: pocos hilos atienden miles de tareas.
- **`async fn`** puede pausarse; **`.await`** espera un resultado y cede el turno mientras tanto.
- Llamar a una `async fn` devuelve un **Future**, que **no hace nada hasta el `.await`** (al revés que las Promises de JS).
- Rust no trae runtime: **Tokio** ejecuta los Futures. `#[tokio::main]` y `#[tokio::test]`.
- **`join!`** = varios a la vez, esperar a todos; **`tokio::spawn`** = tarea independiente.
- **`timeout`** = límite de tiempo; **`select!`** = el primero que termine gana y el resto se cancela.
- **No bloquees** dentro de async: usa las versiones de Tokio y `spawn_blocking` para cálculo pesado.
- Hilos para **calcular**, async para **esperar**. Axum y Loco son async.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[async / await](../../glosario/37-async-tokio/async-await.md) · [Future](../../glosario/37-async-tokio/future.md) · [Runtime async](../../glosario/37-async-tokio/runtime-async.md) · [tokio](../../glosario/37-async-tokio/tokio.md) · [Tarea (task)](../../glosario/37-async-tokio/tarea-task.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 36 · Concurrencia: hilos, canales y Mutex](../36-concurrencia/README.md) · [Índice](../../README.md#hoja-de-ruta) · [38 · API REST con Axum →](../38-api-axum/README.md)
<!-- /nav -->
