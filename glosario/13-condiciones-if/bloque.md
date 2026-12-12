# Bloque

> Lección [13 · Condiciones e if](../../samples/13-condiciones-if/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **bloque** es un trozo de código entre llaves `{ }`. Ya los has visto en funciones, `if` y bucles.

Tiene dos características:
- Las variables creadas **dentro** de un bloque **solo existen dentro** de él; al llegar a la `}` desaparecen.
- Un bloque **produce un valor**: el de su última línea sin `;`. Por eso `let x = { 2 + 3 };` guarda 5 en `x`.

## Ejemplos

```rust
let area = {
    let ancho = 3;
    let alto = 4;
    ancho * alto      // el bloque vale 12
};
// `ancho` ya no existe aquí
```

## Para profundizar

Un bloque `{ ... }` es una expresión que introduce un ámbito léxico nuevo, ejecuta una secuencia de sentencias y se evalúa al valor de su expresión final (o a `()` si no la hay).

- **Ámbito y drop**: los valores creados dentro se liberan al cerrar el bloque, en orden inverso a su declaración. Un bloque sirve para acotar préstamos o soltar un `MutexGuard` antes de tiempo.
- **Bloques especiales**: `unsafe { }`, `async { }` (crea un Future), `const { }` (evaluación al compilar) y bloques etiquetados (`'a: { ... break 'a valor; }`).
- **Inicialización en un paso**: permite construir un valor con pasos intermedios sin dejar variables temporales en el ámbito exterior.
