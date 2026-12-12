# Anotación de tipo

> Lección [10 · Tipos básicos: enteros, decimales, bool y char](../../samples/10-tipos-basicos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **anotación de tipo** es escribir el tipo de forma explícita, con `:` detrás del nombre:

```rust
let edad: u8 = 30;
```

Normalmente no hace falta porque Rust lo deduce, pero es obligatoria cuando Rust no puede decidir solo. El caso típico es convertir texto en número: `let n: i32 = "42".parse().unwrap();`. Sin la anotación, Rust no sabe a qué tipo de número convertirlo.

## Ejemplos

```rust
let a: u8 = 5;
let n: i64 = "42".parse().unwrap();     // sin `: i64`, parse no sabe a qué convertir
let n = "42".parse::<i64>().unwrap();   // misma idea con "turbofish" ::<>
```

## Para profundizar

Una anotación de tipo indica explícitamente el tipo de un enlace, parámetro o expresión con la sintaxis `nombre: Tipo`. Es obligatoria en firmas e ítems globales, y opcional en variables locales cuando la inferencia basta.

- **Cuándo es necesaria localmente**: retornos genéricos (`let n: u64 = s.parse()?`), colecciones vacías sin usos que fijen el tipo y literales que no deben ser `i32`/`f64`.
- **Alternativas**: el *turbofish* `::<T>` en la llamada (`s.parse::<u64>()`), sufijos en literales (`5u8`) y el comodín `_` para anotar parcialmente (`Vec<_>`).
- **Como documentación**: anotar en puntos clave mejora la legibilidad y localiza mejor los errores de inferencia.
