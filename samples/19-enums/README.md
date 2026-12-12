# 19 · Enums, Option y match

> Rust Book: capítulo 6 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p enums` · Tests: `cargo test -p enums`

<!-- nav -->
[← 18 · Structs y métodos](../18-structs/README.md) · [Índice](../../README.md#hoja-de-ruta) · [20 · Colecciones: Vec, String, HashMap →](../20-colecciones/README.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **enum**: un tipo que solo puede ser **una de varias opciones**;
- qué es una **variante** y cómo puede llevar **sus propios datos**;
- cómo usar `match` con enums y por qué la **exhaustividad** te protege;
- por qué Rust **no tiene `null`** y qué usa en su lugar: **`Option`**;
- todas las formas de sacar el valor de un `Option`: `match`, `if let`, `let else`, `unwrap_or`, `unwrap`, `expect`, `?`;
- los atajos `map`, `filter`, `while let` y `matches!`.

Conviene haber leído las lecciones [15](../15-match-patrones/README.md) (`match` y patrones) y [18](../18-structs/README.md) (structs, `impl`, `derive`).

---

## Conceptos desde cero

### 1. El problema: un valor que es una de varias opciones

Un pedido de una tienda puede estar **pendiente**, **enviado**, **entregado** o **cancelado**. Siempre está en **uno** de esos estados, nunca en dos a la vez y nunca en otro distinto.

¿Cómo lo guardarías? Con lo que sabes hasta ahora, quizá con un texto:

```rust
let estado = "enviado";
```

Pero nada impide escribir `"enviadoo"`, `"Enviado"` o `"perdido"`, y el compilador no puede ayudarte: para él son textos sin más. El error aparecería con el programa en marcha. Lo que necesitas es un tipo cuyos **únicos valores posibles** sean esos cuatro.

### 2. Enum: un tipo con opciones fijas

Un **enum** (de *enumeration*, "enumeración") es un tipo que defines tú y que solo puede tomar **uno de una lista fija de valores**. Cada valor posible se llama **variante**.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum EstadoPedido {
    Pendiente,
    Enviado,
    Entregado,
    Cancelado,
}
```

Para usar una variante se escribe `Tipo::Variante`:

```rust
let e = EstadoPedido::Enviado;
println!("{:?}", e);
println!("{}", e == EstadoPedido::Enviado);
```

```text
Enviado
true
```

(Los `derive` son los mismos que en los structs, lección 18: `Debug` para imprimir con `{:?}`, `PartialEq` para comparar con `==`...)

Ahora un error de escritura **no compila**: `EstadoPedido::Enviadoo` no existe.

**Diferencia con un struct:** un struct tiene **todos** sus campos a la vez (un usuario tiene nombre **y** email **y** edad). Un enum es **solo una** de sus variantes (un pedido está pendiente **o** enviado **o** entregado).

### 3. `match` con enums

`match` (lección 15) es la forma natural de actuar según la variante:

```rust
fn texto(e: EstadoPedido) -> &'static str {
    match e {
        EstadoPedido::Pendiente => "esperando pago",
        EstadoPedido::Enviado => "en camino",
        EstadoPedido::Entregado => "recibido",
        EstadoPedido::Cancelado => "cancelado",
    }
}

let e = EstadoPedido::Enviado;
println!("{:?} → {}", e, texto(e));
```

```text
Enviado → en camino
```

#### La exhaustividad te protege

Si olvidas una variante, el compilador te dice **exactamente cuál**:

```rust
match e {
    EstadoPedido::Pendiente => "esperando pago",
    EstadoPedido::Enviado => "en camino",
    EstadoPedido::Entregado => "recibido",
}
```

```text
error[E0004]: non-exhaustive patterns: `EstadoPedido::Cancelado` not covered
  |
  = note: the matched value is of type `EstadoPedido`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
  |
  |     EstadoPedido::Cancelado => todo!(),
```

Esto es muy valioso en un proyecto real. Imagina que mañana añades la variante `Devuelto`: el compilador marcará **cada `match` del programa** que no la trate. Con textos, tendrías que buscarlos a mano y seguramente se te escaparía alguno.

**Consejo:** con tus propios enums, evita el comodín `_ =>`. Si lo usas, las variantes nuevas caerán en él sin avisar y pierdes esta protección.

### 4. Variantes con datos

Lo que hace a los enums de Rust especialmente útiles: **cada variante puede llevar sus propios datos**, y cada una datos distintos.

Por ejemplo, un pago puede ser en efectivo (sin datos extra), con tarjeta (necesitas los últimos 4 dígitos) o por transferencia (necesitas la referencia):

```rust
#[derive(Debug)]
enum Pago {
    Efectivo,                          // sin datos
    Tarjeta { ultimos4: String },      // con campos con nombre, como un struct
    Transferencia(String),             // con datos por posición, como una tupla
}
```

Al crear el valor, se rellenan los datos de esa variante:

```rust
let p1 = Pago::Efectivo;
let p2 = Pago::Tarjeta { ultimos4: String::from("4242") };
let p3 = Pago::Transferencia(String::from("REF-001"));
```

Con `match`, cada brazo **saca los datos** de su variante (es un patrón, lección 15):

```rust
match &p2 {
    Pago::Efectivo => println!("efectivo"),
    Pago::Tarjeta { ultimos4 } => println!("tarjeta ****{ultimos4}"),
    Pago::Transferencia(referencia) => println!("transferencia {referencia}"),
}
```

```text
tarjeta ****4242
```

(Se hace `match &p2` para **prestar** el valor y no moverlo, lección 17.)

**Por qué esto es mejor que un struct con campos opcionales.** Con un struct tendrías `tipo`, `ultimos4` y `referencia`, y nada impediría tener un pago "en efectivo" con número de tarjeta. Con el enum, **los estados imposibles no se pueden ni escribir**: un `Pago::Efectivo` no tiene dónde guardar una tarjeta.

Si vienes de TypeScript: es parecido a una *unión discriminada* (`{ tipo: "efectivo" } | { tipo: "tarjeta", ultimos4: string }`), pero comprobada por el compilador.

### 5. Métodos en enums

Igual que los structs, los enums pueden tener un bloque `impl` con métodos:

```rust
#[derive(Debug)]
enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(u8, u8, u8),
}

impl Mensaje {
    fn describir(&self) -> String {
        match self {
            Mensaje::Salir => "salir".to_string(),
            Mensaje::Mover { x, y } => format!("mover a ({x}, {y})"),
            Mensaje::Escribir(texto) => format!("escribir '{texto}'"),
            Mensaje::CambiarColor(r, g, b) => format!("color ({r}, {g}, {b})"),
        }
    }
}

let mensajes = [
    Mensaje::Salir,
    Mensaje::Mover { x: 3, y: -1 },
    Mensaje::Escribir(String::from("hola")),
    Mensaje::CambiarColor(255, 128, 0),
];
for m in &mensajes {
    println!("{}", m.describir());
}
```

```text
salir
mover a (3, -1)
escribir 'hola'
color (255, 128, 0)
```

### 6. El problema de `null`

En la mayoría de lenguajes, cuando un valor **puede no existir** (buscar un usuario que no está, leer una configuración opcional), se usa `null` (o `undefined` en JavaScript). El problema es que **cualquier** variable puede ser `null` en cualquier momento, y si te olvidas de comprobarlo, el programa falla:

```javascript
const usuario = buscarUsuario(9);   // no existe → null
console.log(usuario.nombre);        // 💥 TypeError: Cannot read properties of null
```

Su inventor, Tony Hoare, lo llamó "el error de los mil millones de dólares" por la cantidad de fallos que ha causado.

**Rust no tiene `null`.** En su lugar, cuando un valor puede faltar, se dice **en el tipo**.

### 7. `Option`: un valor que puede faltar

`Option` es un enum de la librería estándar con dos variantes:

```rust
enum Option<T> {
    Some(T),  // hay un valor, y es este
    None,     // no hay valor
}
```

La `T` significa "cualquier tipo": `Option<i32>` es "quizá un número", `Option<String>` es "quizá un texto". (Cómo funciona esa `T` se explica en la [lección 26](../26-genericos/README.md).) `Option`, `Some` y `None` están siempre disponibles, sin importar nada.

Una función que puede no encontrar un resultado devuelve `Option`:

```rust
fn buscar_usuario(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("Ana"),
        2 => Some("Luis"),
        _ => None,
    }
}

fn dividir(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

println!("{:?} {:?}", dividir(10.0, 2.0), dividir(1.0, 0.0));
```

```text
Some(5.0) None
```

**La clave: `Option<u32>` no es un `u32`.** No puedes usarlo como si el valor estuviera ahí; el compilador te obliga a comprobar antes si es `Some` o `None`:

```rust
fn buscar_edad(id: u32) -> Option<u32> { /* ... */ }

let edad = buscar_edad(1);
println!("{}", edad + 1);
```

```text
error[E0369]: cannot add `{integer}` to `Option<u32>`
  |
  |     println!("{}", edad + 1);
  |                    ---- ^ - {integer}
  |                    |
  |                    Option<u32>
```

Así, el error de JavaScript de arriba **no puede ocurrir**: es imposible olvidarse del caso "no existe".

### 8. Cómo sacar el valor de un `Option`

Hay muchas formas. Elige según qué quieras hacer cuando **no** hay valor:

**`match`**: tratas los dos casos de forma explícita.

```rust
match buscar_usuario(9) {
    Some(nombre) => println!("Encontrado: {nombre}"),
    None => println!("No existe"),
}
```

```text
No existe
```

**`if let`**: solo te interesa el caso `Some`, y en el `None` no haces nada. Es un `match` abreviado:

```rust
if let Some(nombre) = buscar_usuario(2) {
    println!("Hola, {nombre}");
}
```

```text
Hola, Luis
```

**`unwrap_or(valor)`**: si no hay valor, usa uno **por defecto**.

```rust
let nombre = buscar_usuario(9).unwrap_or("anónimo");
println!("{nombre}");
```

```text
anónimo
```

**`let ... else`**: saca el valor o **sale de la función** (lección 15). Ideal para comprobaciones al principio:

```rust
fn saludar(id: u32) -> String {
    let Some(nombre) = buscar_usuario(id) else {
        return String::from("usuario no encontrado");
    };
    format!("Hola, {nombre}")
}

println!("{} | {}", saludar(1), saludar(7));
```

```text
Hola, Ana | usuario no encontrado
```

**`unwrap()`** y **`expect("mensaje")`**: sacan el valor y, **si es `None`, detienen el programa** (panic, lección 12).

```rust
let n = buscar_usuario(1).unwrap();   // Some("Ana") → "Ana"
let m = buscar_usuario(9).unwrap();   // None → panic
```

```text
thread 'main' panicked at src/main.rs:2:31:
called `Option::unwrap()` on a `None` value
```

Con `expect`, el mensaje lo pones tú, y explica qué se esperaba:

```rust
let m = buscar_usuario(9).expect("el usuario 9 debería existir");
```

```text
thread 'main' panicked at src/main.rs:2:31:
el usuario 9 debería existir
```

Úsalos **solo** en tests, en pruebas rápidas o cuando sea imposible que falte el valor. En el resto de casos, trata el `None` con alguna de las formas anteriores.

| Forma | Si es `None`... | Úsala cuando... |
|---|---|---|
| `match` | ejecuta la rama `None` | los dos casos hacen cosas distintas |
| `if let` | no hace nada | solo te importa el caso `Some` |
| `unwrap_or(x)` | usa `x` | hay un valor por defecto razonable |
| `let ... else` | sale de la función | sin el valor no tiene sentido seguir |
| `?` | devuelve `None` a quien llamó | estás dentro de una función que también devuelve `Option` (sección 10) |
| `unwrap()` / `expect()` | **detiene el programa** | tests, prototipos, o si es imposible que falte |

### 9. Transformar un `Option` sin sacarlo: `map` y `filter`

A veces quieres **cambiar** el valor si existe, y dejar `None` si no. Para eso están los métodos de `Option`, que evitan escribir un `match` cada vez.

Reciben una **closure**: una función pequeña escrita en el momento, con los parámetros entre barras. `|p| p * 2` significa "una función que recibe `p` y devuelve `p * 2`". Se explican a fondo en la [lección 29](../29-closures/README.md).

```rust
let config: Option<u16> = Some(8080);
let nada: Option<u16> = None;

println!("{:?}", config.map(|p| p * 2));            // si hay valor, lo transforma
println!("{:?}", nada.map(|p| p * 2));              // si no hay, sigue siendo None
println!("{:?}", config.filter(|p| *p > 1024));     // lo conserva solo si cumple la condición
println!("{}", config.is_some());                   // ¿hay valor?
```

```text
Some(16160)
None
Some(8080)
true
```

`map_or(por_defecto, transformación)` combina las dos ideas: transforma si hay valor, y si no, da un valor por defecto.

```rust
println!("{}", config.map_or(String::from("sin puerto"), |p| format!(":{p}")));
println!("{}", nada.map_or(String::from("sin puerto"), |p| format!(":{p}")));
```

```text
:8080
sin puerto
```

### 10. El operador `?` con `Option`

Dentro de una función que **también devuelve `Option`**, el operador `?` hace esto: "si es `Some`, saca el valor y sigue; si es `None`, **devuelve `None` inmediatamente**".

```rust
fn primera_letra_mayus(s: &str) -> Option<char> {
    let c = s.chars().next()?;   // primera letra; si el texto está vacío, devuelve None
    Some(c.to_ascii_uppercase())
}

println!("{:?} {:?}", primera_letra_mayus("rust"), primera_letra_mayus(""));
```

```text
Some('R') None
```

(`s.chars().next()` da el primer carácter de un texto como `Option<char>`: `None` si está vacío.)

Sin `?` habría que escribir un `match` entero para hacer lo mismo. Lo verás mucho más con `Result` en la [lección 21](../21-errores/README.md).

### 11. Otros atajos: `while let` y `matches!`

**`while let`**: repite un bucle **mientras** el patrón encaje. `pila.pop()` saca el último elemento de una lista y devuelve `Some(elemento)`, o `None` cuando la lista se vacía:

```rust
let mut pila = vec![1, 2, 3];
while let Some(tope) = pila.pop() {
    print!("{tope} ");
}
```

```text
3 2 1
```

**`matches!(valor, patrón)`**: devuelve `true` o `false` según si el valor encaja con el patrón. `..` significa "el resto de campos me da igual":

```rust
let m = Mensaje::Mover { x: 0, y: 5 };
println!("{}", matches!(m, Mensaje::Mover { x: 0, .. }));
```

```text
true
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p enums` y compara lo que sale con el código.

| Nivel | Qué hay | Qué verás |
|---|---|---|
| 🟢 Básico | `Moneda`, `valor_en_centavos()` | Enum simple y `match` exhaustivo (secciones 2–3) |
| 🟡 Intermedio | `Mensaje` con `describir()`, `dividir()`, `sumar_uno()` | Variantes con datos, métodos en enums y `Option` (secciones 4–8) |
| 🔴 Avanzado | `avanzado()` | `if let`, `unwrap_or`, `map`, `filter`, `map_or`, `?`, `while let` y `matches!` (secciones 8–11) |

**Del código:** `{r:02x}` en `describir` muestra un número en hexadecimal con 2 cifras (`255` → `ff`), para construir un color web como `#ff8000`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `non-exhaustive patterns: ... not covered` | Un `match` no trata alguna variante | Añadir el brazo que falta (mejor que `_`) |
| `cannot add ... to Option<u32>` (o similar) | Usar un `Option` como si fuera el valor | Sacar el valor con `match`, `if let`, `unwrap_or`... |
| `expected u32, found Option<u32>` | Pasar un `Option` donde se espera el valor | Ídem |
| Panic `called Option::unwrap() on a None value` | `unwrap()` sobre un `None` | Tratar el `None` o usar `expect` con un mensaje claro |
| `the ? operator can only be used ... in a function that returns Result or Option` | Usar `?` en una función que no devuelve `Option` | Cambiar el tipo de retorno o usar otra forma |

## Cómo funciona Rust por dentro

**Un enum guarda qué variante es y sus datos.** Internamente lleva una pequeña etiqueta que indica la variante, más espacio para los datos de la variante más grande. `match` mira la etiqueta y salta directamente a la rama correcta.

**`Option` no ocupa más memoria (casi nunca).** Rust aprovecha valores que son imposibles en el tipo interior para representar `None`. Por ejemplo, una referencia nunca puede ser la dirección 0, así que `Option<&T>` usa el 0 para `None` y ocupa lo mismo que una referencia. La seguridad de `Option` sale gratis.

**Por qué no existe `null`.** Con `null`, cualquier valor puede faltar y nada te obliga a comprobarlo. Con `Option`, solo pueden faltar los valores cuyo tipo lo dice, y el compilador te obliga a tratar ese caso. El resto de variables **siempre** tienen valor.

**Los estados imposibles no se pueden representar.** Modelar con enums (cada estado con exactamente los datos que necesita) hace que muchos errores de lógica sean errores de compilación. Es una de las técnicas de diseño más útiles de Rust.

## Resumen

- Un **enum** es un tipo que solo puede ser **una** de varias **variantes**: `EstadoPedido::Enviado`.
- Cada variante puede llevar **sus propios datos** (sin datos, con campos o con posiciones).
- `match` sobre un enum es **exhaustivo**: el compilador avisa de cada variante olvidada.
- Los enums pueden tener métodos con `impl`.
- Rust no tiene `null`: usa **`Option<T>`**, que es `Some(valor)` o `None`. Un `Option<T>` no es un `T`, así que hay que comprobarlo antes de usarlo.
- Para sacar el valor: `match`, `if let`, `unwrap_or`, `let ... else`, `?`, y `unwrap`/`expect` solo si es seguro.
- `map`, `filter` y `map_or` transforman un `Option` sin sacarlo; `while let` y `matches!` son atajos para patrones.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Enum](../../glosario/19-enums/enum.md) · [Variante](../../glosario/19-enums/variante.md) · [Option](../../glosario/19-enums/option.md) · [Exhaustividad](../../glosario/19-enums/exhaustividad.md) · [`if let`](../../glosario/19-enums/if-let.md) · [`unwrap` / `expect`](../../glosario/19-enums/unwrap-expect.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 18 · Structs y métodos](../18-structs/README.md) · [Índice](../../README.md#hoja-de-ruta) · [20 · Colecciones: Vec, String, HashMap →](../20-colecciones/README.md)
<!-- /nav -->
