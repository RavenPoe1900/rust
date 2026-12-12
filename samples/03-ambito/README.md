# 03 · Ámbito (scope): dónde existe cada variable

> Rust Book: capítulo 3.3 y 4.1 (ámbito) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p ambito` · Tests: `cargo test -p ambito`

<!-- nav -->
[← 02 · Funciones](../02-funciones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [04 · Recursividad: funciones que se llaman a sí mismas →](../04-recursividad/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es el **ámbito** (*scope*) de una variable y dónde empieza y termina;
- por qué una función no puede usar las variables de otra, y cómo pasarle los datos;
- por qué cambiar un parámetro no cambia el valor original;
- qué es el **sombreado** dentro de un bloque;
- cómo un bloque `{ }` puede producir un valor.

Conviene haber leído la [lección 02](../02-funciones/README.md): funciones, parámetros y valores devueltos.

---

## Conceptos desde cero

En la lección 02 aprendiste a crear funciones. Ahora toca una pregunta que aparece en cuanto tienes más de una función: **¿desde dónde se puede usar cada variable?** La respuesta es el **ámbito**.

### 1. Qué es

El **ámbito** (en inglés *scope*) de una variable es **la zona del código donde esa variable existe** y se puede usar. Empieza en su `let` y termina en la llave `}` que cierra el bloque donde se creó.

Un **bloque** es cualquier trozo de código entre llaves `{ }`: el cuerpo de una función, el de un `if`, o unas llaves sueltas que pongas tú.

Piensa en los bloques como en **habitaciones con ventanas de un solo sentido**:
- desde dentro de una habitación **ves el pasillo** (las variables de fuera);
- desde el pasillo **no ves lo que hay dentro** de la habitación (las variables de dentro);
- cuando sales de la habitación y cierras la puerta (`}`), lo que había dentro **desaparece**.

```text
fn main() {                      ┐
    let fuera = 1;               │ ámbito de `fuera`: hasta el final de main
    {                       ┐    │
        let dentro = 2;     │    │ ámbito de `dentro`: solo este bloque
        // aquí existen `fuera` y `dentro`
    }                       ┘    │ ← `dentro` desaparece aquí
    // aquí solo existe `fuera`  │
}                                ┘ ← `fuera` desaparece aquí
```

### 2. Regla 1: una variable existe hasta la `}` de su bloque

```rust
fn main() {
    let fuera = 1;
    {
        let dentro = 2;
        println!("dentro del bloque: fuera={fuera}, dentro={dentro}");
    }
    println!("fuera del bloque: fuera={fuera}");
}
```

```text
dentro del bloque: fuera=1, dentro=2
fuera del bloque: fuera=1
```

Dentro del bloque se ven las dos variables: `dentro` porque es suya y `fuera` porque está "en el pasillo". Si después del bloque intentas usar `dentro`:

```rust
    println!("{dentro}"); // después de la } del bloque
```

```text
error[E0425]: cannot find value `dentro` in this scope
 --> src/main.rs:8:16
  |
8 |     println!("{dentro}");
  |                ^^^^^^ not found in this scope
```

*not found in this scope* significa "no existe en este ámbito". La variable existió, pero ya desapareció.

### 3. Regla 2: cada función es su propio mundo

Una función **no ve las variables de otra función**, ni siquiera las de `main`. Las llaves de una función son una habitación **sin ventanas**: solo ve sus parámetros y lo que crea dentro.

```rust
fn mostrar() {
    println!("{nombre}"); // ¿qué nombre?
}

fn main() {
    let nombre = "Ana";
    mostrar();
}
```

```text
error[E0425]: cannot find value `nombre` in this scope
 --> src/main.rs:2:16
  |
2 |     println!("{nombre}");
  |                ^^^^^^ not found in this scope

warning: unused variable: `nombre`
 --> src/main.rs:6:9
  |
6 |     let nombre = "Ana";
  |         ^^^^^^ help: if this is intentional, prefix it with an underscore: `_nombre`
```

El compilador da dos avisos: `mostrar` no encuentra `nombre`, y en `main` la variable `nombre` se creó pero nadie la usó.

**La solución: pasar el dato como parámetro.** Los parámetros son **la puerta** por la que entran datos a una función:

```rust
fn mostrar(nombre: &str) {
    println!("{nombre}");
}

fn main() {
    let nombre = "Ana";
    mostrar(nombre);
}
```

```text
Ana
```

Esto no es una molestia, es una ventaja: mirando solo la primera línea de una función (`fn mostrar(nombre: &str)`) sabes **todo** lo que usa. Ninguna función puede leer ni cambiar "a escondidas" las variables de otra.

### 4. Regla 3: el mismo nombre en dos funciones son dos variables distintas

Como cada función es su propio mundo, dos funciones pueden usar el mismo nombre sin molestarse:

```rust
fn a() {
    let x = 10;
    println!("en a: x = {x}");
}

fn b() {
    let x = "hola";
    println!("en b: x = {x}");
}

fn main() {
    a();
    b();
}
```

```text
en a: x = 10
en b: x = hola
```

Las dos `x` no tienen nada que ver: ni siquiera son del mismo tipo.

### 5. Regla 4: un parámetro es una variable nueva de la función

Al llamar a una función, el valor que pasas se **copia** en el parámetro. Si la función cambia su parámetro, **el original no cambia**:

```rust
fn duplicar(mut n: i32) {
    n = n * 2;
    println!("dentro de duplicar: n = {n}");
}

fn main() {
    let n = 5;
    duplicar(n);
    println!("en main: n = {n}");
}
```

```text
dentro de duplicar: n = 10
en main: n = 5
```

- `mut` permite cambiar una variable después de crearla; se explica en la [lección 09](../09-variables/README.md).
- Hay dos `n`: la de `main` y la de `duplicar`. Se llaman igual, pero son cajas distintas. `duplicar` recibe **una copia** del 5 y cambia su copia.
- Si quieres que el cambio llegue a `main`, la función debe **devolver** el nuevo valor: `fn duplicar(n: i32) -> i32 { n * 2 }` y en `main` `let n = duplicar(n);`.
- Esto de "se copia" es así con números. Con textos de tipo `String` y otros datos grandes no se copian, sino que **se mueven**: lo verás en la [lección 16](../16-ownership/README.md).

### 6. Regla 5: un bloque interior puede tapar un nombre de fuera

Si dentro de un bloque creas una variable con el **mismo nombre** que una de fuera, la de dentro **tapa** a la de fuera mientras dura el bloque. Al cerrar el bloque, la de fuera vuelve a verse, **sin cambios**:

```rust
fn main() {
    let x = 1;
    println!("antes del bloque: x = {x}");
    {
        let x = 100;
        println!("dentro del bloque: x = {x}");
    }
    println!("después del bloque: x = {x}");
}
```

```text
antes del bloque: x = 1
dentro del bloque: x = 100
después del bloque: x = 1
```

Esto se llama **sombreado** (*shadowing*): la `x` de dentro "hace sombra" a la de fuera. No la cambia: son dos variables, y la de dentro desaparece en la `}`. Se explica a fondo en la [lección 12](../12-shadowing-overflow-conversiones/README.md).

### 7. Regla 6: un bloque puede producir un valor

Igual que una función devuelve su última línea sin `;`, **un bloque suelto también**. Es útil para hacer un cálculo con variables auxiliares que no quieres que "ensucien" el resto del código:

```rust
fn main() {
    let precio = 20;
    let total = {
        let cantidad = 3;
        let subtotal = precio * cantidad;
        subtotal + 5
    };
    println!("total = {total}");
}
```

```text
total = 65
```

- El bloque ve `precio` (está fuera, "en el pasillo").
- `cantidad` y `subtotal` solo existen dentro del bloque. Al llegar a `};` desaparecen, y solo queda su resultado, guardado en `total`.

### 8. Regla 7: devolver un valor lo saca del ámbito

Las variables de una función desaparecen al terminar la función, pero **el valor que devuelve no se pierde**: sale por el `return` (o por la última línea) y lo recibe quien la llamó.

```rust
fn crear() -> i32 {
    let valor = 42;
    valor
}

fn main() {
    let recibido = crear();
    println!("{recibido}");
}
```

```text
42
```

La variable `valor` ya no existe cuando se imprime, pero su contenido (`42`) vive ahora en `recibido`. Los **parámetros** son la puerta de entrada de una función, y el **valor devuelto** es la puerta de salida. No hay más puertas.

### 9. Resumen de las reglas

| Regla | En una frase |
|---|---|
| 1 | Una variable existe desde su `let` hasta la `}` de su bloque |
| 2 | Una función solo ve sus parámetros y sus variables, nunca las de otra función |
| 3 | El mismo nombre en dos funciones son dos variables independientes |
| 4 | Un parámetro es una variable nueva; cambiarlo no cambia el original |
| 5 | Un nombre de dentro tapa al de fuera hasta la `}` (sombreado) |
| 6 | Un bloque `{ }` puede producir un valor con su última línea sin `;` |
| 7 | Los datos entran por los parámetros y salen por el valor devuelto |

### 10. Errores típicos

| Error | Causa | Solución |
|---|---|---|
| `cannot find value 'x' in this scope` dentro de una función | Usar una variable de otra función (por ejemplo, de `main`) | Pasarla como parámetro |
| `cannot find value 'x' in this scope` después de una `}` | Usar la variable fuera del bloque donde se creó | Crearla en el bloque de fuera, o hacer que el bloque devuelva el valor |
| El valor "no cambia" después de llamar a una función | La función cambió su copia del parámetro | Devolver el valor nuevo y guardarlo: `let n = duplicar(n);` |

**Qué pasa con la memoria al cerrar un ámbito.** Cuando una variable desaparece en la `}`, Rust libera automáticamente la memoria que usaba. Esto es la base de todo el sistema de memoria de Rust: lo verás en la [lección 16](../16-ownership/README.md) (secciones 4 y 9).

**Siguiente paso.** Estas reglas tienen una consecuencia sorprendente cuando una función **se llama a sí misma**: cada llamada tiene **sus propias** variables. Es lo que verás en la lección 04.

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p ambito` y compara lo que sale con el código:

```text
── básico ──
dentro del bloque: fuera=1, dentro=2
fuera del bloque: fuera=1
── intermedio ──
dentro de duplicar_e_imprimir: n = 10
en intermedio: n sigue valiendo 5
después de guardar el resultado: n = 10
── avanzado ──
total_con_envio(20, 3) = 65
dentro del bloque: x = 100
después del bloque: x = 1
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `basico()` | Una variable que existe solo dentro de un bloque |
| 🟡 Intermedio | `duplicar_e_imprimir()`, `duplicado()`, `intermedio()` | Un parámetro es una copia; para sacar el cambio, se devuelve |
| 🔴 Avanzado | `total_con_envio()`, `avanzado()` | Un bloque que produce un valor, y una variable que tapa a otra hasta la `}` |

La línea comentada de `basico()` es el error que verías si usaras `dentro` fuera de su bloque: quita el `//` para verlo. `duplicar_e_imprimir` lleva `mut n` porque cambia su parámetro; `mut` se explica en la [lección 09](../09-variables/README.md).

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `cannot find value 'x' in this scope` dentro de una función | Usar una variable de otra función (por ejemplo, de `main`) | Pasarla como parámetro |
| `cannot find value 'x' in this scope` después de una `}` | Usar la variable fuera del bloque donde se creó | Crearla en el bloque de fuera, o hacer que el bloque devuelva el valor |
| El valor "no cambia" después de llamar a una función | La función cambió su copia del parámetro | Devolver el valor nuevo y guardarlo: `let n = duplicado(n);` |

## Resumen

- El **ámbito** de una variable va de su `let` a la `}` de su bloque; desde dentro se ve lo de fuera, al revés no.
- Una función solo ve sus parámetros y sus propias variables: los datos **entran** por los parámetros y **salen** por el valor devuelto.
- Un parámetro es una variable nueva: cambiarlo no cambia el original.
- Un nombre de dentro tapa al de fuera hasta la `}` (**sombreado**), y un bloque puede producir un valor.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Ámbito (scope)](../../glosario/16-ownership/ambito-scope.md) · [Bloque](../../glosario/13-condiciones-if/bloque.md) · [Shadowing](../../glosario/12-shadowing-overflow-conversiones/shadowing.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 02 · Funciones](../02-funciones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [04 · Recursividad: funciones que se llaman a sí mismas →](../04-recursividad/README.md)
<!-- /nav -->
