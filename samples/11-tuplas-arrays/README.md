# 11 · Tuplas y arrays

> Rust Book: capítulo 3.2 (tipos compuestos) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p tuplas-arrays` · Tests: `cargo test -p tuplas-arrays`

<!-- nav -->
[← 10 · Tipos básicos: enteros, decimales, bool y char](../10-tipos-basicos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [12 · Shadowing, overflow y conversiones →](../12-shadowing-overflow-conversiones/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es una **tupla** y cómo leer sus valores (`.0`, `.1`) o desarmarla;
- qué es un **array**, cómo crearlo, leerlo (`[0]`) y saber su tamaño (`.len()`);
- qué pasa si pides una posición que no existe;
- a usar tuplas y arrays como parámetros y resultados de funciones.

Conviene haber leído la [lección 10](../10-tipos-basicos/README.md) (tipos básicos).

---

## Conceptos desde cero

### 1. Tuplas: varios valores de tipos distintos

Una **tupla** agrupa varios valores, **que pueden ser de tipos distintos**, en uno solo. Se escribe entre paréntesis. Su tamaño es fijo: no se pueden añadir ni quitar elementos.

Úsala para cosas que van juntas, como el nombre, la edad y si está activo un usuario, o las coordenadas de un punto.

**Acceder por posición** con `.0`, `.1`, `.2`... (se empieza a contar en 0):

```rust
let persona = ("Ana", 28, true);
println!("{} {} {}", persona.0, persona.1, persona.2);
```

```text
Ana 28 true
```

**Desarmar** la tupla en variables sueltas (se llama **desestructurar**):

```rust
let persona = ("Ana", 28, true);
let (nombre, edad, activo) = persona;
println!("{nombre} {edad} {activo}");
```

```text
Ana 28 true
```

**Ignorar** un valor que no necesitas con `_`:

```rust
let punto = (3, -2);
let (x, _) = punto;  // solo nos interesa x
println!("{x}");
```

```text
3
```

Las tuplas son muy útiles para que una función **devuelva varios valores** a la vez; lo verás en lecciones posteriores.

### 2. Arrays: varios valores del mismo tipo

Un **array** es una lista de valores **del mismo tipo** y de **tamaño fijo**. Se escribe entre corchetes.

```rust
let dias = ["lun", "mar", "mié"];
println!("{}", dias[0]);    // posición 0 → el primero
println!("{}", dias.len()); // cuántos elementos tiene
println!("{:?}", dias);     // el array entero (formato Debug, lección 07)
```

```text
lun
3
["lun", "mar", "mié"]
```

Crear un array repitiendo un valor:

```rust
let ceros = [0; 4];  // [valor; cantidad]
println!("{:?}", ceros);
```

```text
[0, 0, 0, 0]
```

El tipo de un array incluye **su tamaño**: `[f64; 3]` es "un array de 3 números decimales".

```rust
let notas: [f64; 3] = [7.5, 9.0, 6.0];
let media = (notas[0] + notas[1] + notas[2]) / 3.0;
println!("{media}");
```

```text
7.5
```

**Si pides una posición que no existe**, Rust lo impide. Si la posición está escrita directamente en el código, el compilador lo detecta **antes de ejecutar**:

```rust
let dias = ["lun", "mar"];
println!("{}", dias[5]);
```

```text
error: this operation will panic at runtime
  |
3 |     println!("{}", dias[5]);
  |                    ^^^^^^^ index out of bounds: the length is 2 but the index is 5
```

Si la posición se calcula mientras el programa se ejecuta, el compilador no puede saberla, y el programa se detiene en ese momento. Esto se llama **panic**: el programa encuentra un error del que no puede recuperarse, muestra un mensaje y termina.

```rust
let dias = ["lun", "mar"];
let i = dias.len() + 3; // 5, pero se calcula al ejecutar
println!("{}", dias[i]);
```

```text
thread 'main' panicked at src/main.rs:4:20:
index out of bounds: the len is 2 but the index is 5
```

"Índice fuera de rango: la longitud es 2 pero el índice es 5". Rust **siempre** comprueba que la posición exista. En otros lenguajes, como C, leerías memoria que no te pertenece sin ningún aviso.

Si necesitas una lista que **crezca** (añadir y quitar elementos), se usa `Vec`, que verás en la [lección 20](../20-colecciones/README.md).

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p tuplas-arrays` y compara lo que sale con el código:

```text
── básico ──
nombre: Ana, edad: 28, activa: true
Ana tiene 28 años
── intermedio ──
["lun", "mar", "mié", "jue", "vie"]
primero: lun, último: vie, total: 5
[0, 0, 0]
[7, 9, 8]
── avanzado ──
min = 3, max = 8
suma de [7, 9, 6] = 22
matriz[1][0] = 3
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Una tupla, sus campos `.0`, `.1`, `.2` y cómo desarmarla con `let` |
| 🟡 Intermedio | `intermedio()` | Arrays: leer por posición, `.len()`, `[0; 3]` y cambiar un elemento |
| 🔴 Avanzado | `minimo_y_maximo()`, `suma()`, `avanzado()` | Devolver dos valores con una tupla, recibir un array y un array de arrays |

`minimo_y_maximo` usa `if ... else` como expresión: cada rama produce una tupla ([lección 13](../13-condiciones-if/README.md)). El tipo `[i32; 3]` del parámetro de `suma` significa "un array de exactamente 3 enteros": si le pasas uno de 4, no compila.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| Panic `index out of bounds` | Posición que no existe en un array | Comprobar con `.len()` antes |
| `mismatched types: expected an array with a size of 3, found one with a size of 4` | Pasar un array de otro tamaño | El tamaño forma parte del tipo: usar el que se pide |
| `no field '3' on type ({integer}, char, bool)` | Pedir un campo de tupla que no existe | Los campos van de `.0` a uno menos que su número de elementos |

## Resumen

- **Tupla**: varios valores de tipos distintos, en orden; se leen con `.0`, `.1`... o se desarman con `let (a, b) = t;`.
- **Array**: varios valores del mismo tipo y tamaño fijo; se leen con `[0]` y `.len()` da el tamaño.
- Una posición fuera del array detiene el programa (*panic*).
- Una tupla permite que una función devuelva varios valores a la vez.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Array](../../glosario/11-tuplas-arrays/array.md) · [Tipo compuesto](../../glosario/11-tuplas-arrays/tipo-compuesto.md) · [Tupla](../../glosario/11-tuplas-arrays/tupla.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 10 · Tipos básicos: enteros, decimales, bool y char](../10-tipos-basicos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [12 · Shadowing, overflow y conversiones →](../12-shadowing-overflow-conversiones/README.md)
<!-- /nav -->
