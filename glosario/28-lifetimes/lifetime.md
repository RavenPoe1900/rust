# Lifetime

> Lección [28 · Lifetimes (tiempos de vida)](../../samples/28-lifetimes/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **lifetime** (tiempo de vida) de un valor es el **tramo de código durante el que existe**: desde que se crea hasta que termina su bloque `{ }`. El de una referencia es el tramo durante el que se usa.

Rust exige una sola regla: **una referencia nunca puede vivir más que el valor al que apunta**. Así es imposible usar memoria ya liberada (una *referencia colgante*):

```rust
let r;
{
    let x = 5;
    r = &x;
}               // x muere aquí
println!("{r}"); // ❌ error[E0597]: `x` does not live long enough
```

El compilador lo comprueba solo, al compilar. Casi siempre no tienes que escribir nada.

## Ejemplos

```rust
let r;
{
    let x = 5;
    r = &x;          // ERROR: `x` does not live long enough
}                    // x muere aquí...
println!("{r}");     // ...pero r se usaría después
```

## Para profundizar

Un *lifetime* es una región del programa durante la cual una referencia es válida. Es un concepto **exclusivamente de compilación**: el compilador lo infiere para cada préstamo y comprueba que ninguna referencia se use fuera de la región en la que su referente está vivo.

- **No es la vida del valor**: un lifetime describe cuánto dura un *préstamo*, que está acotado por la vida del valor, pero no son lo mismo.
- **Subtipado**: `'a: 'b` ("`'a` sobrevive a `'b`") permite usar una referencia más longeva donde se espera una más corta.
- **Errores comunes**: `E0597` (el valor no vive lo suficiente), `E0106` (falta un especificador de lifetime) y `E0716` (temporal liberado mientras sigue prestado).
- **Sin coste**: los lifetimes no existen en el binario; solo restringen qué programas compilan.
