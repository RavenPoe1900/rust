# 13 · Condiciones e if

> Rust Book: capítulo 3.5 · Código de la lección: [src/main.rs](src/main.rs)
> Ejecutar: `cargo run -p condiciones-if` · Tests: `cargo test -p condiciones-if`

<!-- nav -->
[← 12 · Shadowing, overflow y conversiones](../12-shadowing-overflow-conversiones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [14 · Bucles y rangos →](../14-bucles-rangos/README.md)
<!-- /nav -->

## Qué vas a aprender

Al terminar esta lección sabrás:

- qué es el **control de flujo**: hacer que el programa tome decisiones;
- cómo **comparar** valores (`==`, `!=`, `<`, `>`, `<=`, `>=`) y combinar condiciones (`&&`, `||`, `!`);
- cómo decidir con **`if`**, `else if` y `else`;
- cómo usar un `if` para **dar valor** a una variable.

Conviene haber leído las lecciones [02](../02-funciones/README.md) (funciones) y [10](../10-tipos-basicos/README.md) (tipos, `bool`).

---

## Conceptos desde cero

### 1. Qué es el control de flujo

Hasta ahora los programas se ejecutaban **en línea recta**: primera instrucción, segunda, tercera... y fin. Pero un programa real necesita:

- **tomar decisiones**: "si el usuario es mayor de edad, déjalo pasar; si no, muestra un aviso";
- **repetir** cosas: "por cada producto del carrito, suma su precio".

El **control de flujo** son las herramientas que cambian el orden en que se ejecutan las instrucciones. En Rust son `if`, `match` (decidir) y `loop`, `while`, `for` (repetir).

### 2. Comparaciones y condiciones

Para decidir hace falta una **condición**: una pregunta cuya respuesta es `true` (verdadero) o `false` (falso), es decir, un valor de tipo `bool` (lección 10).

Las condiciones se construyen **comparando** valores:

| Operador | Significa | Ejemplo | Resultado |
|---|---|---|---|
| `==` | igual a | `5 == 5` | `true` |
| `!=` | distinto de | `5 != 3` | `true` |
| `<` | menor que | `3 < 1` | `false` |
| `>` | mayor que | `10 > 3` | `true` |
| `<=` | menor o igual | `4 <= 4` | `true` |
| `>=` | mayor o igual | `edad >= 18` | depende de `edad` |

Ojo: `=` (un igual) **guarda** un valor en una variable; `==` (dos iguales) **compara**.

Y se **combinan** con operadores lógicos:

| Operador | Significa | Es `true` cuando... |
|---|---|---|
| `&&` | Y | las dos condiciones son verdaderas |
| `\|\|` | O | al menos una es verdadera |
| `!` | NO | la condición es falsa (la invierte) |

```rust
let edad = 20;
let tiene_entrada = true;
let llueve = false;

println!("{}", edad >= 18 && tiene_entrada); // mayor de edad Y con entrada
println!("{}", llueve || edad > 30);         // llueve O es mayor de 30
println!("{}", !llueve);                     // NO llueve
```

```text
true
false
true
```

### 3. Decidir con `if`

`if` ("si") ejecuta un bloque de código **solo si** la condición es verdadera.

```rust
let temperatura = 30;
if temperatura > 25 {
    println!("Hace calor");
}
```

```text
Hace calor
```

Con `else` ("si no") indicas qué hacer cuando la condición es falsa:

```rust
let nota = 4;
if nota >= 5 {
    println!("Aprobado");
} else {
    println!("Suspenso");
}
```

```text
Suspenso
```

Con `else if` encadenas varias condiciones. Se comprueban **en orden** y se ejecuta **solo la primera** que sea verdadera:

```rust
let n = 0;
if n < 0 {
    println!("negativo");
} else if n == 0 {
    println!("cero");
} else {
    println!("positivo");
}
```

```text
cero
```

**La condición tiene que ser un `bool`.** En JavaScript puedes escribir `if (1)` o `if (texto)` y el lenguaje lo interpreta como verdadero o falso. En Rust no: hay que escribir una comparación de verdad.

```rust
let n = 1;
if n {
    println!("sí");
}
```

```text
error[E0308]: mismatched types
  |
2 |     if n {
  |        ^ expected `bool`, found integer
```

La solución es comparar: `if n != 0 { ... }`.

### 4. `if` también produce un valor

En Rust, un `if` puede **producir un valor** y guardarlo en una variable, igual que una función devuelve su última línea (lección 02). Cada rama "devuelve" su última línea **sin `;`**:

```rust
let edad = 20;
let tipo = if edad >= 18 { "adulto" } else { "menor" };
println!("{tipo}");
```

```text
adulto
```

```rust
let precio = 100;
let es_socio = true;
let a_pagar = if es_socio { precio * 90 / 100 } else { precio };
println!("{a_pagar}");
```

```text
90
```

Esto sustituye al operador ternario de otros lenguajes (`condicion ? a : b`), que en Rust no existe.

Para que funcione hay dos reglas:

**Todas las ramas deben producir el mismo tipo.** Rust necesita saber el tipo de la variable, y no puede ser "texto o número según el caso":

```rust
let v = if x > 2 { "grande" } else { 0 };
```

```text
error[E0308]: `if` and `else` have incompatible types
  |
  |     let v = if x > 2 { "grande" } else { 0 };
  |                        --------          ^ expected `&str`, found integer
  |                        |
  |                        expected because of this
```

**Tiene que haber `else`.** Si la condición fuera falsa, la variable se quedaría sin valor:

```rust
let v = if x > 2 { "grande" };
```

```text
error[E0317]: `if` may be missing an `else` clause
  = note: `if` expressions without `else` evaluate to `()`
```

---

## Qué hay en el código

[src/main.rs](src/main.rs) está dividido en tres niveles. Ejecútalo con `cargo run -p condiciones-if` y compara lo que sale con el código:

```text
── básico ──
5 > 3: true, 5 == 3: false, 5 != 3: true
puede_entrar(20, true) = true
puede_entrar(15, true) = false
¿domingo es fin de semana? true
!true = false
── intermedio ──
Hace calor
-3 es negativo, 0 es cero, 7 es positivo
── avanzado ──
tipo = adulto
entrada para 8 años: 5 €
entrada para 30 años: 10 €
entrada para 70 años: 7 €
```

| Nivel | Función | Qué verás |
|---|---|---|
| 🟢 Básico | `puede_entrar()`, `es_fin_de_semana()`, `basico()` | Comparaciones y condiciones combinadas con `&&`, `\|\|` y `!` |
| 🟡 Intermedio | `clasificar()`, `intermedio()` | `if` / `else if` / `else` |
| 🔴 Avanzado | `precio_entrada()`, `avanzado()` | `if` que produce un valor, en una variable y como resultado de una función |

`-> &'static str` en `clasificar` significa "devuelve un texto fijo escrito en el código"; el `'static` se explica en la [lección 28](../28-lifetimes/README.md). `avanzado` recorre varias edades con `for`, que se explica en la [lección 14](../14-bucles-rangos/README.md). El test `if_produce_valor` comprueba los **límites** (12 y 65): es donde suelen estar los errores con `<` y `<=`.

## Errores comunes

| Error del compilador | Causa | Solución |
|---|---|---|
| `expected bool, found integer` en un `if` | Usar un número como condición | Comparar: `if n != 0` |
| `if and else have incompatible types` | Cada rama devuelve un tipo distinto | Hacer que todas devuelvan el mismo tipo |
| `if may be missing an else clause` | `if` sin `else` usado como valor | Añadir el `else` |

## Cómo funciona Rust por dentro

**Casi todo produce un valor.** `if`, `match`, `loop` y los bloques `{ }` producen un valor (se llaman **expresiones**, [lección 02](../02-funciones/README.md)). Por eso no hace falta el operador ternario (`condición ? a : b` de otros lenguajes) y se puede escribir `let x = if ... { a } else { b };`. Para que funcione, todas las ramas deben tener el mismo tipo.

**Sin valores "truthy".** En JavaScript, `if (0)`, `if ("")` o `if (null)` son falsos. En Rust la condición tiene que ser `bool`: no hay conversiones escondidas, así que una condición siempre significa exactamente lo que pone.

## Resumen

- **Condiciones**: comparaciones combinadas con `&&`, `||` y `!`. Siempre de tipo `bool`.
- **`if` / `else if` / `else`** decide qué código ejecutar; la primera rama cuya condición es verdadera gana.
- Un `if` también puede **producir un valor**: todas las ramas del mismo tipo y con `else`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Bloque](../../glosario/13-condiciones-if/bloque.md) · [Condicional (`if`)](../../glosario/13-condiciones-if/condicional-if.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 12 · Shadowing, overflow y conversiones](../12-shadowing-overflow-conversiones/README.md) · [Índice](../../README.md#hoja-de-ruta) · [14 · Bucles y rangos →](../14-bucles-rangos/README.md)
<!-- /nav -->
