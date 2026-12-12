# `assert!` / `assert_eq!`

> Lección [32 · Testing](../../samples/32-testing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Son las **macros de comprobación** que se usan en los tests. Si la comprobación no se cumple, hacen panic, y el test se marca como fallido:

| Macro | Comprueba |
|---|---|
| `assert!(condición)` | que la condición es `true` |
| `assert_eq!(a, b)` | que `a == b` |
| `assert_ne!(a, b)` | que `a != b` |

Cuando `assert_eq!` falla, muestra los dos valores (`left: 4`, `right: 5`), así que se ve enseguida qué salió mal. La costumbre es poner primero el resultado real y después el esperado.

Las tres aceptan un mensaje propio al final, con `{}` como `println!`: `assert!(es_par(n), "esperaba que {n} fuera par")`.

## Ejemplos

```rust
assert!(lista.is_empty());
assert_eq!(sumar(2, 2), 4, "la suma debería ser 4");
assert_ne!(id_a, id_b);
// fallo: assertion `left == right` failed
//   left: 5
//  right: 4
```

## Para profundizar

Son las macros de aserción de la librería estándar. Si la condición no se cumple, provocan un panic que marca el test como fallido:

- **`assert!(cond, "msg {}", x)`**: comprueba una condición booleana.
- **`assert_eq!(izq, der)`** / **`assert_ne!`**: comparan con `PartialEq` y, al fallar, muestran ambos valores con `Debug` (los tipos deben implementar los dos traits).
- **`debug_assert!` y variantes**: solo se ejecutan en el perfil `dev`. Sirven para comprobar invariantes costosas en el código de producción sin penalizar `release`.

- **Fuera de los tests**: `assert!` es válido en código normal para verificar invariantes; el panic indica un bug.
- **Crates útiles**: `pretty_assertions` (diferencias coloreadas) y `assert_matches!` (comparar con un patrón).
