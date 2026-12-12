# Tupla

> Lección [11 · Tuplas y arrays](../../samples/11-tuplas-arrays/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **tupla** agrupa varios valores, **que pueden ser de tipos distintos**, entre paréntesis: `("Ana", 30, true)`. Su tamaño es fijo.

Se accede a cada valor por su posición, empezando en 0 (`persona.0`, `persona.1`), o se desarma en variables sueltas: `let (nombre, edad, activo) = persona;`.

Es útil para valores que van juntos (las coordenadas de un punto) y para que una función devuelva varios resultados a la vez.

## Ejemplos

```rust
fn min_max(v: &[i32]) -> (i32, i32) {
    (*v.iter().min().unwrap(), *v.iter().max().unwrap())
}

let (min, max) = min_max(&[4, 1, 9]);
println!("{min} {max}"); // 1 9
```

## Para profundizar

Una tupla es un tipo producto anónimo de aridad fija, cuyos elementos pueden ser de tipos distintos: `(i32, &str, bool)`. Se accede por índice estático (`.0`, `.1`) o se desestructura con un patrón.

- **Layout**: el compilador puede reordenar los campos para minimizar el relleno (*padding*); no hay garantía de orden en memoria.
- **Usos**: devolver varios valores, claves compuestas en `HashMap<(i32, i32), V>` y elementos de iteradores (`enumerate`, `zip`).
- **Límite práctico**: cuando el significado de cada posición no es obvio, un `struct` con nombres es más mantenible. Una *tuple struct* (`struct Rgb(u8, u8, u8)`) es el punto intermedio.
