# 15 · match, patrones y let else

> Rust Book: capítulos 6.2, 6.3 y 18 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p match-patrones` · Tests: `cargo test -p match-patrones`

<!-- nav -->
[← 14 · Bucles y rangos](../14-bucles-rangos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [16 · Ownership →](../16-ownership/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- cómo elegir entre muchas opciones con **`match`** y por qué debe cubrir todos los casos;
- patrones con `|`, rangos, `_`, tuplas y **guardas**;
- qué es un **patrón** y cómo se usa para comprobar y desarmar valores a la vez;
- cómo funciona **`let ... else`**.

Conviene haber leído las lecciones [11](../11-tuplas-arrays/README.md) (tuplas) y [13](../13-condiciones-if/README.md) (`if`).

---

## Conceptos desde cero

### 1. Elegir entre muchas opciones: `match`

`match` compara un valor con una lista de **opciones** y ejecuta la que coincide. Es como el `switch` de otros lenguajes, pero más potente y más seguro.

```rust
let dia = 3;
let nombre = match dia {
    1 => "lunes",
    2 => "martes",
    3 => "miércoles",
    _ => "otro",
};
println!("{nombre}");
```

```text
miércoles
```

Cómo se lee:
- cada línea `valor => resultado` se llama **brazo**;
- los brazos se comprueban **en orden** y se usa **el primero** que coincide;
- `_` significa "**cualquier otro valor**" (es el comodín);
- igual que `if`, `match` **produce un valor** que se puede guardar.

**Varias opciones en un brazo** con `|` ("o"):

```rust
let c = 'e';
match c {
    'a' | 'e' | 'i' | 'o' | 'u' => println!("vocal"),
    _ => println!("consonante"),
}
```

```text
vocal
```

**Rangos** con `..=`:

```rust
let edad = 15;
let etapa = match edad {
    0..=12 => "niñez",
    13..=17 => "adolescencia",
    _ => "adultez",
};
println!("{etapa}");
```

```text
adolescencia
```

#### `match` obliga a cubrir todos los casos

Esta es la gran diferencia con `switch`: si existe algún valor posible que ningún brazo cubre, **no compila**. Se llama **exhaustividad**.

```rust
let dia = 3;
let n = match dia {
    1 => "lunes",
    2 => "martes",
};
```

```text
error[E0004]: non-exhaustive patterns: `i32::MIN..=0_i32` and `3_i32..=i32::MAX` not covered
  = note: the matched value is of type `i32`
```

El compilador dice exactamente qué valores faltan: desde el mínimo de `i32` hasta 0, y desde 3 hasta el máximo. Se arregla añadiendo `_ => ...`.

Esto evita el error clásico de olvidar un caso. Lo verás aprovechado de verdad con los `enum` en la [lección 19](../19-enums/README.md): si añades una opción nueva, el compilador te señala cada `match` que debes actualizar.

#### Condiciones extra: guardas

Un brazo puede llevar un `if` adicional, llamado **guarda**. El brazo solo se usa si el valor coincide **y** la condición es verdadera:

```rust
let n = -4;
match n {
    x if x < 0 => println!("{x} es negativo"),
    0 => println!("cero"),
    x => println!("{x} es positivo"),
}
```

```text
-4 es negativo
```

Aquí `x` **captura** el valor (le pone un nombre) para poder usarlo en la guarda y en el resultado.

### 2. Patrones: comprobar y desarmar a la vez

Lo que va a la izquierda de `=>` en un `match` se llama **patrón**: describe la **forma** que debe tener el valor. Un patrón puede comprobar el valor y, al mismo tiempo, **sacar partes** de él y guardarlas en variables.

Ya los has usado sin saberlo: `let (nombre, edad) = persona;` (lección 11) usa un patrón para desarmar una tupla.

Con una tupla en un `match`:

```rust
let punto = (0, 7);
match punto {
    (0, 0) => println!("origen"),
    (0, y) => println!("eje Y en {y}"),   // x debe ser 0; y se guarda
    (x, 0) => println!("eje X en {x}"),
    (x, y) => println!("({x}, {y})"),     // cualquier otro punto
}
```

```text
eje Y en 7
```

Un ejemplo clásico que combina todo: FizzBuzz. Para cada número, "Fizz" si es múltiplo de 3, "Buzz" si es múltiplo de 5 y "FizzBuzz" si lo es de los dos:

```rust
for i in 1..=15 {
    let texto = match (i % 3, i % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => i.to_string(),
    };
    print!("{texto} ");
}
```

```text
1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz
```

`.to_string()` convierte un valor en texto (`String`). Hace falta para que todas las ramas devuelvan el mismo tipo: el número `i` también tiene que convertirse en texto.

Resumen de lo que puede ir en un patrón:

| Patrón | Coincide con |
|---|---|
| `3` | exactamente ese valor |
| `1 \| 2` | cualquiera de los dos |
| `1..=9` | cualquier valor del rango |
| `_` | cualquier cosa (y no la guarda) |
| `x` | cualquier cosa, y la guarda en `x` |
| `(0, y)` | una tupla cuyo primer valor es 0; guarda el segundo en `y` |

### 3. `let ... else`: seguir solo si el patrón encaja

A veces quieres sacar un valor y, **si no se puede, salir de la función**. Para eso existe `let ... else`.

Recuerda de la [lección 12](../12-shadowing-overflow-conversiones/README.md) que `parse` devuelve `Ok(valor)` si el texto era un número o `Err(...)` si no. Con `let Ok(edad) = ... else { ... }` dices: "si el resultado es `Ok`, guarda el número en `edad` y sigue; si no, ejecuta el `else`":

```rust
fn leer_edad(texto: &str) -> Option<u32> {
    let Ok(edad) = texto.trim().parse::<u32>() else {
        return None; // no era un número: salimos
    };
    Some(edad) // aquí edad siempre existe
}

fn main() {
    println!("{:?} {:?}", leer_edad(" 42 "), leer_edad("abc"));
}
```

```text
Some(42) None
```

- `.trim()` quita los espacios del principio y del final del texto.
- `Option<u32>` significa "puede devolver un número (`Some(n)`) o nada (`None`)". Se explica en la [lección 19](../19-enums/README.md).
- El `else` **tiene que salir** de la función (con `return`) o del bucle (con `break` o `continue`). Así Rust garantiza que, después de esa línea, `edad` siempre tiene valor.

---

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p match-patrones` y compara lo que sale con el código:

```text
── básico ──
1 → lunes
6 → fin de semana
9 → no existe
── intermedio ──
edad 70 → tercera edad
1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz 
── avanzado ──
(3, 4) → primer cuadrante
(0, 5) → sobre un eje
x = 10, y = 20
parsear ' 42 ' → Some(42)
parsear 'abc' → None
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `nombre_del_dia()`, `basico()` | `match` con valores, `\|` y `_` |
| 🟡 Intermedio | `etapa()`, `fizzbuzz()`, `intermedio()` | Rangos, guardas y `match` sobre una tupla |
| 🔴 Avanzado | `cuadrante()`, `parsear_edad()`, `avanzado()` | Patrones que desarman, `let` con patrón y `let ... else` |

`parsear_edad` devuelve `Option<u32>` (`Some(edad)` o `None`, [lección 19](../19-enums/README.md)) y usa `Ok(...)`, el resultado de `parse` cuando sale bien ([lección 21](../21-errores/README.md)). `.trim()` quita los espacios del principio y del final. `.to_string()` convierte un texto fijo en un `String`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `non-exhaustive patterns` | `match` sin cubrir todos los valores | Añadir los brazos que faltan o `_ => ...` |
| `unreachable pattern` (aviso) | Un brazo nunca se usa porque otro anterior ya lo cubre (por ejemplo, `_` antes que otros) | Poner `_` al final |
| `match arms have incompatible types` | Cada brazo devuelve un tipo distinto | Hacer que todos devuelvan el mismo tipo |
| `else clause of let...else does not diverge` | El `else` de un `let ... else` no sale de la función | Terminar el `else` con `return`, `break` o `panic!` |

## Cómo funciona Rust por dentro

**Por qué `match` comprueba todos los casos.** El compilador analiza los patrones y demuestra que cubren todos los valores posibles del tipo, incluidos los rangos: `0..=12`, `13..=17` y `18..` cubren todos los números positivos. Así un caso olvidado se convierte en un error de compilación y no en un fallo en producción.

**`let else` garantiza que la variable existe.** Como la rama `else` está obligada a salir, el compilador sabe que el código posterior solo se ejecuta cuando el patrón encajó, y deja usar la variable con total seguridad.

## Resumen

- **`match`** elige entre opciones con patrones (`|`, rangos, `_`, tuplas, guardas) y obliga a cubrir todos los casos.
- Un **patrón** comprueba la forma de un valor y lo desarma a la vez; `let` también usa patrones.
- **`let ... else`** saca un valor con un patrón o sale de la función si no encaja.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[`match`](../../glosario/15-match-patrones/match.md) · [Patrón](../../glosario/15-match-patrones/patron.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 14 · Bucles y rangos](../14-bucles-rangos/README.md) · [Índice](../../README.md#hoja-de-ruta) · [16 · Ownership →](../16-ownership/README.md)
<!-- /nav -->
