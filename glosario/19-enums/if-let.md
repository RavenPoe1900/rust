# `if let`

> Lección [19 · Enums, Option y match](../../samples/19-enums/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`if let` es un `match` abreviado para cuando **solo te interesa un caso** y quieres ignorar los demás:

```rust
if let Some(nombre) = buscar_usuario(1) {
    println!("Hola, {nombre}");
}
```

Se lee: "si el valor encaja con `Some(nombre)`, guarda lo de dentro en `nombre` y ejecuta el bloque". Tiene dos parientes: `while let` (repetir mientras encaje) y `let ... else` (sacar el valor o salir de la función si no encaja).

## Ejemplos

```rust
let config: Option<u32> = Some(8080);

if let Some(puerto) = config {
    println!("escuchando en {puerto}");
}

let Some(puerto) = config else {
    return; // si es None, salimos aquí
};
```

## Para profundizar

`if let PATRÓN = EXPR { ... } else { ... }` es azúcar sintáctico para un `match` con un brazo de interés y un brazo `_`. Ejecuta el bloque solo si el patrón encaja, y dentro de él quedan disponibles los enlaces del patrón.

- **`while let`**: el mismo concepto en un bucle; se repite mientras el patrón encaje (`while let Some(x) = pila.pop()`).
- **`let ... else`**: enlaza en el ámbito actual o ejecuta un bloque que debe divergir (`return`, `break`, `continue`, `panic!`). Evita el anidamiento y es ideal para validaciones al inicio de una función.
- **Cadenas** (edición 2024): `if let Some(x) = a && x > 0 { ... }` combina patrones y condiciones.
- **Cuándo no usarlo**: si hay que tratar varias variantes de forma distinta, `match` es más claro y conserva la exhaustividad.
