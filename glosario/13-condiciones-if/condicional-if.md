# Condicional (`if`)

> Lección [13 · Condiciones e if](../../samples/13-condiciones-if/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`if` ("si") ejecuta un bloque de código **solo si** una condición es verdadera. Con `else` ("si no") se indica qué hacer en caso contrario, y con `else if` se encadenan más condiciones.

```rust
if nota >= 5 { println!("Aprobado"); } else { println!("Suspenso"); }
```

Dos particularidades de Rust: la condición **tiene que ser un `bool`** (no vale `if 1`), y un `if` puede **producir un valor**: `let tipo = if edad >= 18 { "adulto" } else { "menor" };`.

## Ejemplos

```rust
let n = -3;
let signo = if n > 0 { "positivo" } else if n < 0 { "negativo" } else { "cero" };

// if n { }  → ERROR: expected `bool`, found integer
```

## Para profundizar

`if` es una expresión condicional cuya condición debe ser exactamente de tipo `bool`. No existe el concepto de *truthy* o *falsy*.

- **Como expresión**: cuando se usa su valor, debe haber rama `else` y todas las ramas deben tener el mismo tipo. Un `if` sin `else` vale `()`.
- **Sin paréntesis obligatorios** en la condición; las llaves son obligatorias incluso con una sola línea, lo que elimina el error clásico del `if` sin llaves de C.
- **Variantes con patrones**: `if let` y las cadenas `if let ... && cond` (edición 2024) combinan una comprobación estructural con condiciones booleanas.
