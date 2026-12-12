# Borrow checker

> Lección [17 · Referencias y borrowing](../../samples/17-borrowing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **borrow checker** ("revisor de préstamos") es la parte del compilador que comprueba, antes de ejecutar, que todos los préstamos cumplen las reglas:

- nunca hay una referencia de escritura a la vez que otra cualquiera al mismo valor;
- ninguna referencia se usa después de que el valor se haya liberado.

Si algo no cumple, no compila. Sus mensajes indican dónde empieza cada préstamo (`borrow occurs here`) y dónde se vuelve a usar (`later used here`); la solución suele ser reordenar el código para que un préstamo termine antes de empezar el siguiente.

## Ejemplos

```rust
let mut v = vec![1, 2, 3];
let primero = &v[0];     // préstamo de lectura
v.push(4);               // ERROR: cannot borrow `v` as mutable because it is also borrowed as immutable
println!("{primero}");   // (push podría mover el Vec y dejar `primero` apuntando a nada)
```

## Para profundizar

El *borrow checker* es el análisis estático del compilador que verifica, sobre la representación intermedia MIR, que todos los préstamos respetan las reglas de exclusividad y de vida. Es la pieza que hace posibles las garantías de seguridad de memoria de Rust sin coste en ejecución.

- **NLL (*Non-Lexical Lifetimes*)**: calcula la vida de cada préstamo según el flujo de control real (hasta su último uso), no según el bloque léxico.
- **Conservador**: rechaza algunos programas correctos que no puede demostrar seguros (por ejemplo, ciertos préstamos condicionales). En esos casos se reestructura el código o se usan herramientas como `split_at_mut`, índices o mutabilidad interior.
- **Errores típicos**: `E0499` (dos `&mut` simultáneos), `E0502` (`&` y `&mut` simultáneos), `E0505` (mover un valor prestado), `E0597` (el valor no vive lo suficiente).
