# 04 · Recursividad: funciones que se llaman a sí mismas

> Rust Book: no tiene un capítulo propio; se apoya en los capítulos 3.3 (funciones) y 4.1 (la pila) · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p recursividad` · Tests: `cargo test -p recursividad`

<!-- nav -->
[← 03 · Ámbito (scope): dónde existe cada variable](../03-ambito/README.md) · [Índice](../../README.md#hoja-de-ruta) · [05 · Funciones como valores →](../05-funciones-como-valores/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es una función **recursiva** y sus dos ingredientes: **caso base** y **paso recursivo**;
- a escribir cuenta atrás, factorial, suma de cifras y Fibonacci;
- por qué **cada llamada tiene sus propias variables** (el ámbito en la recursividad);
- qué es la **pila de llamadas** y por qué se puede desbordar;
- cuándo usar recursividad y cuándo un bucle.

Conviene haber leído las lecciones [02](../02-funciones/README.md) (funciones) y [03](../03-ambito/README.md) (ámbito).

---

## Conceptos desde cero

### 1. Qué es

Una función **recursiva** es una función que **se llama a sí misma**. Sirve para resolver un problema grande reduciéndolo a **una versión un poco más pequeña del mismo problema**, una y otra vez, hasta llegar a una versión tan pequeña que la respuesta es obvia.

Piensa en una **fila de personas a oscuras**. Quieres saber en qué puesto estás, pero no ves el principio de la fila. Así que preguntas a la persona de delante: "¿en qué puesto estás tú?". Ella tampoco lo sabe, y pregunta a la de delante, y así sucesivamente... hasta llegar a la **primera persona**, que no tiene a nadie delante y sabe que es la **1**. Esa respuesta vuelve hacia atrás: la segunda dice "2", la tercera "3"... y te llega a ti.

Toda función recursiva tiene **dos ingredientes obligatorios**:

| Ingrediente | Qué es | En la fila |
|---|---|---|
| **Caso base** | La situación tan simple que se responde **sin** volver a llamarse | La primera persona: "soy la 1" |
| **Paso recursivo** | Llamarse a sí misma con un problema **más pequeño**, que acerque al caso base | Preguntar a la persona de delante y sumar 1 |

Si falta el caso base, o el paso recursivo no acerca a él, la función se llama a sí misma **para siempre** (lo verás en "Errores típicos").

**Un adelanto que necesitas: `if`.** Para decidir si estás en el caso base se usa `if`, que se explica en la [lección 13](../13-condiciones-if/README.md). Aquí basta con esto: `if condición { ... }` ejecuta lo que hay entre llaves **solo si** la condición es verdadera. `==` significa "es igual a" y `<` "es menor que".

### 2. Ejemplo 1: cuenta atrás

```rust
fn cuenta_atras(n: i32) {
    if n == 0 {
        println!("¡Despegue!");
        return;
    }
    println!("{n}...");
    cuenta_atras(n - 1);
}

fn main() {
    cuenta_atras(3);
}
```

```text
3...
2...
1...
¡Despegue!
```

- **Caso base:** `n == 0`. Imprime "¡Despegue!" y sale con `return`, sin volver a llamarse.
- **Paso recursivo:** imprime `n` y se llama con `n - 1`, un número más cerca de 0.
- Lo que pasa: `cuenta_atras(3)` → `cuenta_atras(2)` → `cuenta_atras(1)` → `cuenta_atras(0)`, que es el caso base.

### 3. Ejemplo 2: factorial

El **factorial** de un número es la multiplicación de todos los enteros desde 1 hasta él: el factorial de 5 es `5 × 4 × 3 × 2 × 1 = 120`. Fíjate en que `5 × 4 × 3 × 2 × 1` es lo mismo que `5 × (factorial de 4)`. Es decir, el factorial de `n` es `n` por el factorial de `n - 1`: un problema más pequeño del mismo tipo. Por definición, el factorial de 0 es 1.

```rust
fn factorial(n: u64) -> u64 {
    if n == 0 {
        return 1;
    }
    n * factorial(n - 1)
}

fn main() {
    println!("{}", factorial(1));
    println!("{}", factorial(5));
    println!("{}", factorial(20));
}
```

```text
1
120
2432902008176640000
```

- `u64` es un tipo de número entero **sin signo** (solo positivos) que admite valores muy grandes, hasta unos 18 trillones. Los tipos de números se ven en la [lección 10](../10-tipos-basicos/README.md).
- **Caso base:** `n == 0` devuelve 1.
- **Paso recursivo:** `n * factorial(n - 1)`. Para multiplicar, primero tiene que **esperar** a que `factorial(n - 1)` termine y devuelva su resultado.

### 4. Ejemplo 3: sumar las cifras de un número

Las cifras de 1234 suman `1 + 2 + 3 + 4 = 10`. Se resuelve así: la última cifra, más la suma de las cifras del resto del número.

```rust
fn suma_digitos(n: u32) -> u32 {
    if n < 10 {
        return n;
    }
    n % 10 + suma_digitos(n / 10)
}

fn main() {
    println!("{}", suma_digitos(1234));
}
```

```text
10
```

- `n % 10` es el **resto** de dividir entre 10, que es la última cifra: `1234 % 10 = 4`.
- `n / 10` con números enteros **quita la última cifra**: `1234 / 10 = 123` (los decimales se descartan).
- **Caso base:** un número de una sola cifra (`n < 10`) suma él mismo.
- Las llamadas: `4 + suma_digitos(123)` → `3 + suma_digitos(12)` → `2 + suma_digitos(1)` → `1`. Total: `4 + 3 + 2 + 1 = 10`.

### 5. Ejemplo 4: dos llamadas a la vez (Fibonacci)

La **sucesión de Fibonacci** empieza en 0 y 1, y cada número es la suma de los dos anteriores: 0, 1, 1, 2, 3, 5, 8, 13...

```rust
fn fibonacci(n: u32) -> u32 {
    if n < 2 {
        return n;
    }
    fibonacci(n - 1) + fibonacci(n - 2)
}

fn main() {
    println!("{} {} {} {} {} {} {}", fibonacci(0), fibonacci(1), fibonacci(2), fibonacci(3), fibonacci(4), fibonacci(5), fibonacci(10));
}
```

```text
0 1 1 2 3 5 55
```

Aquí cada llamada hace **dos** llamadas, que a su vez hacen dos cada una... Es correcto, pero **repite mucho trabajo**: para calcular `fibonacci(5)` se calcula `fibonacci(2)` tres veces por separado. Con números grandes se vuelve muy lento. Por eso la recursividad no siempre es la mejor opción (ver "Recursividad o bucle" más abajo).

### 6. El ámbito en la recursividad

Esta es la parte más importante. En la [lección 03](../03-ambito/README.md) viste que cada función tiene **sus propias variables**. Con la recursividad eso va más lejos: **cada llamada** tiene sus propias variables, aunque sea la misma función.

Cuando `factorial(3)` llama a `factorial(2)`, no se "reutiliza" la `n` que valía 3. Se crea una **`n` nueva** que vale 2, en una caja aparte. La `n` que vale 3 sigue intacta, **esperando** a que la llamada de dentro termine.

Piensa en un **montón de hojas de papel**. Cada llamada coge una hoja nueva, apunta en ella sus variables y la pone **encima** del montón. Solo se trabaja en la hoja de arriba. Cuando una llamada termina, tira su hoja y se vuelve a la de debajo, que está **tal como se dejó**.

#### Verlo en acción: una traza de `factorial(3)`

Esta versión imprime lo que hace cada llamada. El parámetro extra `nivel` cuenta cuántas llamadas hay encima, y se usa para sangrar el texto. `"    ".repeat(nivel)` repite cuatro espacios `nivel` veces: es un **método**, algo que se escribe detrás de un valor con un punto (se explican en la [lección 18](../18-structs/README.md)).

```rust
fn factorial(n: u64, nivel: usize) -> u64 {
    let sangria = "    ".repeat(nivel);
    println!("{sangria}entra factorial({n})");
    if n == 0 {
        println!("{sangria}caso base: devuelve 1");
        return 1;
    }
    let resto = factorial(n - 1, nivel + 1);
    let resultado = n * resto;
    println!("{sangria}sale factorial({n}): {n} * {resto} = {resultado}");
    resultado
}

fn main() {
    let r = factorial(3, 0);
    println!("resultado final: {r}");
}
```

```text
entra factorial(3)
    entra factorial(2)
        entra factorial(1)
            entra factorial(0)
            caso base: devuelve 1
        sale factorial(1): 1 * 1 = 1
    sale factorial(2): 2 * 1 = 2
sale factorial(3): 3 * 2 = 6
resultado final: 6
```

Fíjate en tres cosas:

1. **Cada nivel de sangría es una llamada distinta**, con su propia `n`, su propia `sangria`, su propio `resto` y su propio `resultado`.
2. **Las llamadas "entran" de arriba abajo y "salen" de abajo arriba.** `factorial(3)` es la primera en empezar y la **última en terminar**: tiene que esperar a todas las demás.
3. **Al salir, cada llamada recupera su `n` intacta.** Cuando `factorial(2)` termina, `factorial(3)` sigue teniendo `n = 3`, aunque mientras tanto se hayan creado otras tres `n` con valores distintos.

#### Las variables de cada llamada no se pisan

Este ejemplo crea una variable `local` en cada llamada y la imprime **después** de que la llamada interior haya terminado:

```rust
fn bajar(n: i32) {
    let local = n * 10;
    if n > 0 {
        bajar(n - 1);
    }
    println!("vuelvo a bajar({n}): mi local sigue valiendo {local}");
}

fn main() {
    bajar(2);
}
```

```text
vuelvo a bajar(0): mi local sigue valiendo 0
vuelvo a bajar(1): mi local sigue valiendo 10
vuelvo a bajar(2): mi local sigue valiendo 20
```

Hay tres variables `local` a la vez (0, 10 y 20), una por llamada. Ninguna llamada puede ver ni cambiar la `local` de otra: se cumplen las mismas reglas de ámbito que entre funciones distintas. La única forma de pasar datos entre llamadas son los **parámetros** (hacia dentro) y el **valor devuelto** (hacia fuera).

#### Lo que va antes de la llamada se hace "a la ida"; lo de después, "a la vuelta"

```rust
fn ida_y_vuelta(n: i32) {
    if n == 0 {
        println!("  (caso base)");
        return;
    }
    println!("ida {n}");
    ida_y_vuelta(n - 1);
    println!("vuelta {n}");
}

fn main() {
    ida_y_vuelta(3);
}
```

```text
ida 3
ida 2
ida 1
  (caso base)
vuelta 1
vuelta 2
vuelta 3
```

El código que está **antes** de la llamada recursiva se ejecuta en orden 3, 2, 1. El que está **después** se ejecuta en orden inverso, 1, 2, 3, porque cada llamada tiene que esperar a que termine la siguiente antes de seguir. Cambiar una línea de sitio (antes o después de la llamada) le da la vuelta al orden.

#### La pila de llamadas

El "montón de hojas" existe de verdad: se llama **pila de llamadas** (*call stack*). Es una zona de memoria donde cada llamada en curso guarda sus parámetros y variables. Mientras se calcula el caso base de `factorial(3)`, la pila está así:

```text
            ┌──────────────────────────┐
  arriba →  │ factorial(0)   n = 0     │  ← la que se ejecuta ahora
            ├──────────────────────────┤
            │ factorial(1)   n = 1     │  esperando el resultado de factorial(0)
            ├──────────────────────────┤
            │ factorial(2)   n = 2     │  esperando el resultado de factorial(1)
            ├──────────────────────────┤
            │ factorial(3)   n = 3     │  esperando el resultado de factorial(2)
            ├──────────────────────────┤
            │ main           r = ?     │  esperando el resultado de factorial(3)
            └──────────────────────────┘
```

Cada vez que una llamada termina, su "hoja" se quita de arriba y la de debajo continúa. Esta pila (*stack*) es la misma de la que habla la [lección 16](../16-ownership/README.md).

### 7. La pila tiene un límite

La pila de llamadas **no es infinita**: suele tener unos pocos megabytes. Si una recursión es **demasiado profunda**, la pila se llena y el programa se detiene, aunque la función sea correcta:

```rust
fn contar(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    1 + contar(n - 1)
}

fn main() {
    println!("{}", contar(1000));
    println!("{}", contar(1_000_000));
}
```

```text
1000

thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

- `contar(1000)` funciona: 1000 hojas caben en la pila.
- `contar(1_000_000)` necesita un millón de hojas a la vez, y la pila **se desborda** (*stack overflow*). `1_000_000` es un millón: el `_` solo sirve para leerlo mejor.
- Curiosidad: con `cargo run --release` este mismo programa **sí** funciona e imprime `1000000`, porque al optimizar el compilador convierte esta recursión en un bucle. No cuentes con ello: en modo normal falla, y no todas las recursiones se pueden convertir así.

### 8. Recursividad o bucle

Casi todo lo que se hace con recursividad se puede hacer con un **bucle** (repetir un trozo de código mientras se cumpla una condición, [lección 14](../14-bucles-rangos/README.md)). El mismo `contar`, con un bucle `while`, no usa la pila y funciona con un millón:

```rust
fn contar(n: u64) -> u64 {
    let mut total = 0;
    let mut i = n;
    while i > 0 {
        total += 1;
        i -= 1;
    }
    total
}

fn main() {
    println!("{}", contar(1_000_000));
}
```

```text
1000000
```

| | Recursividad | Bucle |
|---|---|---|
| Cómo repite | La función se llama a sí misma | Un trozo de código se repite |
| Variables | Unas nuevas en cada llamada | Las mismas, que van cambiando (`mut`) |
| Memoria | Una "hoja" en la pila por cada llamada | Fija, no crece |
| Límite | La pila se puede desbordar | Ninguno por la pila |
| Cuándo usarla | Problemas que se dividen en partes del mismo tipo: árboles, carpetas dentro de carpetas, menús dentro de menús | Repetir algo muchas veces, recorrer listas |

**Regla práctica:** en Rust, usa un **bucle** cuando sea igual de claro. Usa la **recursividad** cuando el problema tenga forma de "cosas dentro de cosas" (verás un ejemplo con tipos recursivos en la [lección 35](../35-smart-pointers/README.md)) y sepas que la profundidad será pequeña.

### 9. Errores típicos

**Olvidar el caso base.** La función se llama a sí misma sin parar. El compilador lo detecta y avisa:

```rust
fn cuenta_atras(n: i32) {
    println!("{n}");
    cuenta_atras(n - 1);
}
```

```text
warning: function cannot return without recursing
 --> src/main.rs:1:1
  |
1 | fn cuenta_atras(n: i32) {
  | ^^^^^^^^^^^^^^^^^^^^^^^ cannot return without recursing
2 |     println!("{n}");
3 |     cuenta_atras(n - 1);
  |     ------------------- recursive call site
  |
  = help: a `loop` may express intention better if this is on purpose
```

Es un **aviso** (*warning*), no un error, así que el programa se compila y se ejecuta. Imprime 3, 2, 1, 0, -1, -2... unos cientos de miles de números, hasta que la pila se llena:

```text
-130885

thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

**Un caso base que nunca se alcanza.** Más traicionero: hay caso base, pero los pasos se lo **saltan**. Aquí se resta de 2 en 2 empezando en 3, así que nunca se llega exactamente a 0:

```rust
fn de_dos_en_dos(n: i32) {
    if n == 0 {
        println!("fin");
        return;
    }
    println!("{n}");
    de_dos_en_dos(n - 2);
}

fn main() {
    de_dos_en_dos(3);
}
```

```text
3
1
-1
-3
-5
...

thread 'main' has overflowed its stack
fatal runtime error: stack overflow, aborting
```

Esta vez el compilador **no avisa**: como existe un `return`, no puede saber que nunca se ejecutará. Para evitarlo, usa una condición que cubra todos los casos: `if n <= 0` (menor o igual que 0) en vez de `if n == 0`.

**El resultado no cabe en el tipo.** El factorial crece muy rápido. `factorial(20)` cabe en un `u64`, pero `factorial(21)` ya no:

```text
thread 'main' panicked at src/main.rs:5:5:
attempt to multiply with overflow
```

*attempt to multiply with overflow* significa "la multiplicación se ha salido del tamaño máximo del tipo". Este problema no es de la recursividad, sino del tipo de número; se explica en la [lección 12](../12-shadowing-overflow-conversiones/README.md).

| Error | Causa | Solución |
|---|---|---|
| `warning: function cannot return without recursing` | No hay caso base | Añadir un `if` que devuelva sin llamarse |
| `has overflowed its stack` | Recursión infinita, o demasiado profunda | Revisar que el caso base se alcanza; si es muy profunda, usar un bucle |
| `has overflowed its stack` sin ningún aviso | El paso recursivo se salta el caso base | Usar `<=` o `<` en la condición, no solo `==` |
| `attempt to multiply with overflow` | El resultado es más grande de lo que cabe en el tipo | Usar un tipo más grande (`u64`, `u128`) o limitar la entrada |

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p recursividad` y compara lo que sale con el código:

```text
── básico ──
3...
2...
1...
¡Despegue!
factorial(5) = 120
── intermedio ──
suma_digitos(1234) = 10
fibonacci(10) = 55
── avanzado ──
entra factorial(3)
    entra factorial(2)
        entra factorial(1)
            entra factorial(0)
            caso base: devuelve 1
        sale factorial(1): 1 * 1 = 1
    sale factorial(2): 2 * 1 = 2
sale factorial(3): 3 * 2 = 6
resultado final: 6
suma hasta 100: recursiva = 5050, bucle = 5050
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `cuenta_atras()`, `factorial()`, `basico()` | Caso base y paso recursivo |
| 🟡 Intermedio | `suma_digitos()`, `fibonacci()`, `intermedio()` | Reducir un problema a uno más pequeño; dos llamadas a la vez |
| 🔴 Avanzado | `factorial_con_traza()`, `suma_hasta_recursiva()`, `suma_hasta_bucle()`, `avanzado()` | La traza de las llamadas con sangría, y la misma suma con recursividad y con un bucle |

`suma_hasta_bucle` usa `while`, que se explica en la [lección 14](../14-bucles-rangos/README.md). El último test comprueba que el bucle suma hasta un millón sin problemas, cosa que la versión recursiva no puede hacer en modo debug (desbordaría la pila). En los tests, `for n in [0, 1, 10, 100]` repite la comprobación con varios valores.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `warning: function cannot return without recursing` | Función recursiva sin caso base | Añadir un `if` que devuelva sin llamarse |
| `thread 'main' has overflowed its stack` | Recursión infinita, o demasiado profunda | Revisar que el caso base se alcanza; si es muy profunda, usar un bucle |
| `has overflowed its stack` sin ningún aviso | El paso recursivo se salta el caso base | Usar `<=` o `<` en la condición, no solo `==` |
| `attempt to multiply with overflow` | El resultado no cabe en el tipo de número | Usar un tipo más grande o limitar la entrada |

## Resumen

- Una función **recursiva** se llama a sí misma; necesita un **caso base** y un paso que se acerque a él.
- **Cada llamada tiene sus propias variables**: al volver de una llamada interior, las de la llamada exterior siguen intactas.
- Lo que va antes de la llamada recursiva se ejecuta "a la ida"; lo de después, "a la vuelta", en orden inverso.
- Las llamadas en curso se guardan en la **pila de llamadas**, que tiene un límite: para repetir muchas veces, usa un bucle.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Caso base](../../glosario/04-recursividad/caso-base.md) · [Recursividad](../../glosario/04-recursividad/recursividad.md) · [Pila de llamadas (stack)](../../glosario/16-ownership/stack-pila.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 03 · Ámbito (scope): dónde existe cada variable](../03-ambito/README.md) · [Índice](../../README.md#hoja-de-ruta) · [05 · Funciones como valores →](../05-funciones-como-valores/README.md)
<!-- /nav -->
