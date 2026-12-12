# Etiqueta de bucle

> Lección [14 · Bucles y rangos](../../samples/14-bucles-rangos/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **etiqueta** es un nombre que se le pone a un bucle, empezando por una comilla simple: `'externo:`.

Sirve cuando tienes un bucle dentro de otro: un `break` normal solo sale del bucle **más cercano**, pero `break 'externo` sale del bucle que tiene esa etiqueta, aunque esté más afuera. Lo mismo con `continue 'externo`.

## Ejemplos

```rust
'filas: for fila in 0..5 {
    for col in 0..5 {
        if fila * col == 6 {
            println!("encontrado en ({fila}, {col})");
            break 'filas; // sale de los DOS bucles
        }
    }
}
```

## Para profundizar

Una etiqueta (`'nombre:`) identifica un bucle o un bloque para que `break` y `continue` actúen sobre él en lugar de sobre el bucle más interno.

- **`break 'etiqueta`** sale del bucle etiquetado; **`continue 'etiqueta`** pasa a su siguiente iteración.
- **Con valor**: `break 'etiqueta valor` funciona en `loop` y en bloques etiquetados, que sirven para salidas tempranas sin una función auxiliar.
- **Alternativa**: cuando el anidamiento crece, extraer una función y usar `return` suele ser más legible.
