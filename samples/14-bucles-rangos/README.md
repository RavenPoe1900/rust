# 14 · Bucles y rangos

> Rust Book: capítulo 3.5 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p bucles-rangos` · Tests: `cargo test -p bucles-rangos`

<!-- nav -->
[← 13 · Condiciones e if](../13-condiciones-if/README.md) · [Índice](../../README.md#hoja-de-ruta) · [15 · match, patrones y let else →](../15-match-patrones/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- los tres tipos de **bucle**: `loop`, `while` y `for`;
- qué es un **rango** (`1..10`, `1..=10`) y cómo recorrerlo al revés;
- `break` y `continue`, y cómo `loop` puede devolver un valor;
- cómo salir de bucles anidados con **etiquetas**;
- el ámbito dentro de los bucles, y cuándo usar un bucle o recursividad.

Conviene haber leído la [lección 13](../13-condiciones-if/README.md) (condiciones e `if`).

---

## Conceptos desde cero

### 1. Bucles: repetir código

Un **bucle** repite un bloque de código. Cada repetición se llama **iteración**. Rust tiene tres bucles; cada uno encaja en una situación distinta:

| Bucle | Se repite... | Úsalo cuando... |
|---|---|---|
| `loop` | para siempre, hasta que lo pares con `break` | no sabes cuántas veces, y decides dentro cuándo parar |
| `while` | mientras una condición sea verdadera | la parada depende de una condición |
| `for` | una vez por cada elemento de una lista o rango | recorres elementos (es el más usado) |

#### `loop` y `break`

`loop` repite **sin fin**. Para salir se usa `break` ("romper"):

```rust
let mut intentos = 0;
loop {
    intentos += 1;
    println!("intento {intentos}");
    if intentos == 3 {
        break; // sale del bucle
    }
}
```

```text
intento 1
intento 2
intento 3
```

`loop` puede **devolver un valor** con `break valor`. Este ejemplo busca el primer múltiplo de 7 a partir de 30 (`%` da el resto de la división; si el resto es 0, es múltiplo):

```rust
let mut n = 30;
let multiplo = loop {
    if n % 7 == 0 {
        break n; // sale Y devuelve n
    }
    n += 1;
};
println!("{multiplo}");
```

```text
35
```

#### `while`

`while` ("mientras") comprueba la condición **antes** de cada iteración y se detiene cuando es falsa:

```rust
let mut cuenta = 3;
while cuenta > 0 {
    println!("{cuenta}...");
    cuenta -= 1;
}
println!("¡Despegue!");
```

```text
3...
2...
1...
¡Despegue!
```

Si la condición nunca llega a ser falsa (por ejemplo, olvidas el `cuenta -= 1`), el bucle no termina nunca y el programa se queda colgado. Para pararlo, pulsa `Ctrl+C` en la terminal.

#### `for`

`for` recorre los elementos de una colección, uno por uno. En cada iteración, la variable (aquí `fruta`) toma el valor del siguiente elemento:

```rust
let frutas = ["manzana", "pera", "uva"];
for fruta in frutas {
    println!("Me gusta la {fruta}");
}
```

```text
Me gusta la manzana
Me gusta la pera
Me gusta la uva
```

Es el bucle más usado porque **no puede salirse de la lista**: no hay posiciones que calcular ni riesgo de pedir una que no existe.

#### `continue`: saltar a la siguiente iteración

`continue` salta el resto del código de esa iteración y pasa a la siguiente. Este ejemplo imprime solo los impares:

```rust
for i in 1..=6 {
    if i % 2 == 0 {
        continue; // si es par, sáltalo
    }
    print!("{i} ");
}
```

```text
1 3 5
```

### 2. Rangos

Un **rango** es una secuencia de números consecutivos. Se usan sobre todo con `for`:

| Rango | Números | Se lee |
|---|---|---|
| `1..4` | 1, 2, 3 | de 1 hasta 4, **sin** incluir el 4 |
| `1..=3` | 1, 2, 3 | de 1 hasta 3, **incluido** |
| `(1..=3).rev()` | 3, 2, 1 | el mismo rango al revés (*reverse*) |

```rust
for i in 1..4 { print!("{i} "); }          // 1 2 3
for i in 1..=3 { print!("{i} "); }         // 1 2 3
for i in (1..=3).rev() { print!("{i} "); } // 3 2 1
```

Ejemplo: sumar los números del 1 al 100.

```rust
let mut suma = 0;
for i in 1..=100 {
    suma += i;
}
println!("{suma}");
```

```text
5050
```

#### Recorrer con la posición: `.enumerate()`

Si además del elemento necesitas su **posición**, `.iter().enumerate()` te da las dos cosas en una tupla `(posición, elemento)`:

```rust
let frutas = ["manzana", "pera", "uva"];
for (i, fruta) in frutas.iter().enumerate() {
    println!("{i}: {fruta}");
}
```

```text
0: manzana
1: pera
2: uva
```

(`.iter()` y `.enumerate()` son **iteradores**, que verás a fondo en la [lección 30](../30-iteradores/README.md). De momento, úsalo como una receta.)

### 3. Bucles dentro de bucles y etiquetas

Un bucle puede ir dentro de otro. El de dentro se ejecuta completo en cada iteración del de fuera. Por ejemplo, para recorrer una tabla por filas y columnas.

El problema: `break` solo sale del bucle **más cercano**. Para salir de **los dos** a la vez, se pone una **etiqueta** al de fuera (un nombre que empieza por `'`) y se usa `break 'etiqueta`:

```rust
'externo: for fila in 1..=3 {
    for col in 1..=3 {
        if fila * col == 4 {
            println!("encontrado {fila}x{col}");
            break 'externo; // sale de los dos bucles
        }
    }
}
```

```text
encontrado 2x2
```

Sin la etiqueta, el `break` solo saldría del bucle de `col`, y el de `fila` seguiría buscando.
### 4. Ámbito dentro de `if` y de los bucles

Las llaves de un `if` o de un bucle son un **bloque**, así que siguen las reglas de ámbito de la [lección 03](../03-ambito/README.md): lo que se crea dentro **desaparece en su `}`**.

**Una variable creada dentro de un `if` no existe después:**

```rust
fn main() {
    let edad = 20;
    if edad >= 18 {
        let mensaje = "mayor de edad";
        println!("{mensaje}");
    }
    println!("{mensaje}");
}
```

```text
error[E0425]: cannot find value `mensaje` in this scope
 --> src/main.rs:7:16
  |
7 |     println!("{mensaje}");
  |                ^^^^^^^
  |
help: the binding `mensaje` is available in a different scope in the same function
 --> src/main.rs:4:13
  |
4 |         let mensaje = "mayor de edad";
  |             ^^^^^^^
```

El compilador te dice que `mensaje` existe, pero "en otro ámbito". La solución es que el `if` **produzca el valor** ([lección 13, sección 4](../13-condiciones-if/README.md)) y guardarlo fuera:

```rust
fn main() {
    let edad = 20;
    let mensaje = if edad >= 18 { "mayor de edad" } else { "menor de edad" };
    println!("{mensaje}");
}
```

```text
mayor de edad
```

**Cada vuelta de un bucle es un bloque nuevo.** Las variables creadas dentro del cuerpo se crean **de cero en cada vuelta** y desaparecen al terminarla. Lo que tiene que durar entre vueltas (un total, un contador) se crea **antes** del bucle:

```rust
fn main() {
    let mut total = 0;
    for i in 1..=3 {
        let mut contador = 0;
        contador += i;
        total += i;
        println!("vuelta {i}: contador = {contador}, total = {total}");
    }
    println!("al final: total = {total}");
}
```

```text
vuelta 1: contador = 1, total = 1
vuelta 2: contador = 2, total = 3
vuelta 3: contador = 3, total = 6
al final: total = 6
```

`contador` vuelve a valer 0 en cada vuelta (solo llega a contener `i`); `total`, creado fuera, va acumulando.

**La variable del `for` solo existe dentro del bucle:**

```rust
fn main() {
    for i in 1..=3 {
        let cuadrado = i * i;
        println!("vuelta {i}: cuadrado = {cuadrado}");
    }
    println!("{i}");
}
```

```text
error[E0425]: cannot find value `i` in this scope
 --> src/main.rs:6:16
  |
6 |     println!("{i}");
  |                ^ not found in this scope
```

Si necesitas el último valor después del bucle, guárdalo en una variable `mut` creada antes.

### 5. Bucle o recursividad

Repetir algo también se puede hacer con una función que **se llama a sí misma** (recursividad, [lección 04](../04-recursividad/README.md)). Sumar de 1 a 100 de las dos maneras:

```rust
fn suma_hasta(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    n + suma_hasta(n - 1)
}

fn main() {
    let mut total = 0;
    for i in 1..=100 {
        total += i;
    }
    println!("con bucle: {total}");
    println!("con recursividad: {}", suma_hasta(100));
}
```

```text
con bucle: 5050
con recursividad: 5050
```

Dan lo mismo, pero no cuestan lo mismo: cada llamada recursiva ocupa un hueco en la **pila de llamadas**, y con muchas repeticiones (por ejemplo, un millón) la pila se desborda. El bucle usa siempre la misma memoria. **En Rust, para repetir, usa un bucle**; reserva la recursividad para problemas con forma de "cosas dentro de cosas" (la comparación completa está en la lección 04).

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p bucles-rangos` y compara lo que sale con el código:

```text
── básico ──
3... 2... 1... ¡Despegue!
suma de 1 a 100 = 5050
── intermedio ──
primer múltiplo de 7 desde 30: 35
1 2 3 3 2 1 
1 3 5 7 9 
0: manzana
1: pera
── avanzado ──
par que suma 10 → Some((1, 9))
   1   2   3   4
   2   4   6   8
   3   6   9  12
   4   8  12  16
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `suma_hasta()`, `basico()` | `while` con cuenta atrás y `for` sobre un rango con un total creado antes del bucle |
| 🟡 Intermedio | `primer_multiplo()`, `intermedio()` | `loop` con `break valor`, rangos `..` y `..=`, `.rev()`, `continue` y `.enumerate()` |
| 🔴 Avanzado | `primer_par_que_suma()`, `tabla_de_multiplicar()`, `avanzado()` | Bucles anidados y `break 'externo` |

**Cosas del código que se explican en lecciones posteriores:**

- `&[i32]` en `primer_par_que_suma`: "una lista de números prestada" ([lección 17](../17-borrowing/README.md)). `numeros.len()` da cuántos hay y `numeros[i]` el de la posición `i`.
- `Option<(i32, i32)>`, `Some(...)` y `None`: "puede que haya un par o puede que no" ([lección 19](../19-enums/README.md)).
- `.iter().enumerate()`: recorre una lista dando también la posición de cada elemento ([lección 30](../30-iteradores/README.md)).
- `{:4}` en `tabla_de_multiplicar` reserva 4 espacios para cada número, para que las columnas queden alineadas ([lección 07](../07-macros-y-formato/README.md)).

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| El programa no termina | Bucle `while` o `loop` cuya condición de salida nunca se cumple | Revisar que la variable cambie; `Ctrl+C` para parar |
| `cannot find value 'i' in this scope` después de un bucle | La variable del `for` (o una creada dentro) solo existe dentro del bucle | Guardar lo que necesites en una variable `mut` creada antes |
| Un total que "se reinicia" en cada vuelta | La variable se creó dentro del bucle | Crearla antes del bucle |
| Falta o sobra una vuelta | Confundir `a..b` (sin `b`) con `a..=b` (con `b`) | Comprobar el último valor del rango |

## Cómo funciona Rust por dentro

**Por qué `for` es seguro y rápido.** `for x in 1..10` no usa un índice que puedas calcular mal: el rango produce los números uno a uno hasta que se acaban. El compilador lo traduce al mismo código que un bucle con contador, pero sin la posibilidad de salirse de la lista.

**`loop` y el compilador.** Un `loop` sin `break` nunca termina, y el compilador lo sabe. Por eso `let x = loop { ... break valor; }` tiene tipo, y una función cuyo cuerpo es un `loop` sin `break` no necesita devolver nada.

## Resumen

- **`loop`** repite hasta `break` (y puede devolver un valor); **`while`** repite mientras se cumpla una condición; **`for`** recorre elementos o rangos.
- **Rangos**: `a..b` (sin incluir `b`), `a..=b` (incluido), `.rev()` al revés.
- **`continue`** salta a la siguiente vuelta; **`break 'etiqueta`** sale de bucles anidados.
- Cada vuelta es un bloque nuevo: lo que deba durar entre vueltas se crea antes del bucle.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Bucle](../../glosario/14-bucles-rangos/bucle.md) · [Etiqueta de bucle](../../glosario/14-bucles-rangos/etiqueta-de-bucle.md) · [Rango](../../glosario/14-bucles-rangos/rango.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 13 · Condiciones e if](../13-condiciones-if/README.md) · [Índice](../../README.md#hoja-de-ruta) · [15 · match, patrones y let else →](../15-match-patrones/README.md)
<!-- /nav -->
