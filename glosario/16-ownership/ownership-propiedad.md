# Ownership (propiedad)

> Lección [16 · Ownership](../../samples/16-ownership/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

El **ownership** (propiedad) es el sistema con el que Rust decide **cuándo liberar la memoria**, sin recolector de basura y sin que tengas que hacerlo a mano. Se basa en tres reglas:

1. Cada valor tiene **un dueño**: la variable que lo guarda.
2. Solo puede haber **un dueño a la vez**.
3. Cuando el dueño **sale de su ámbito** (llega la `}` de su bloque), el valor **se libera**.

El compilador comprueba estas reglas antes de ejecutar; si no se cumplen, no compila. A cambio, la memoria se libera siempre en el momento justo.

## Ejemplos

```rust
{
    let s = String::from("hola"); // s es la dueña del texto
    println!("{s}");
} // aquí s sale del ámbito → el texto se libera automáticamente
```

## Para profundizar

El *ownership* es el modelo de gestión de memoria de Rust, verificado al compilar. Tiene tres reglas:

1. Cada valor tiene exactamente **un dueño** (un enlace, un campo o un elemento de una colección).
2. Solo puede haber un dueño a la vez; la propiedad se transfiere (*move*) explícitamente.
3. Cuando el dueño sale de su ámbito, el valor se destruye (*drop*) de forma determinista.

- **Resultado**: liberación automática sin recolector de basura y sin `free` manual. Desaparecen las clases de errores *use-after-free*, *double free* y la mayoría de fugas de memoria.
- **RAII**: el mismo mecanismo gestiona cualquier recurso (archivos, sockets, candados), no solo memoria.
- **Compartir**: cuando hacen falta varios dueños se recurre de forma explícita a `Rc`/`Arc`; para acceder sin poseer, a los préstamos (`&`/`&mut`).
